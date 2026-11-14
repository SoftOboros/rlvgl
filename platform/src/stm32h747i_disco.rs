//! STM32H747I-DISCO display and touch drivers.
//!
//! Offers a minimal bring-up path for the discovery board's MIPI-DSI display
//! and touch peripherals. The display driver enables LTDC and DSI clocks,
//! issues a short initialization sequence to the OTM8009A panel, and configures
//! layer 1 for an RGB565 framebuffer. Touch input is provided via the FT5336
//! controller. Backlight PWM and panel reset control are wired through
//! `embedded-hal` traits.

// Register offsets and fields are spelled out, zeros included, to mirror the
// reference manual one-to-one.
#![allow(clippy::identity_op)]
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
use crate::PixelFmt;
#[cfg(feature = "stm32h747i_disco")]
use crate::ft5336::Ft5336;
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
use crate::hwcore::addr::PhysAddr;
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
use crate::hwcore::surface::{BackBuffer, FrameBuffer, FrontBuffer};
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
use crate::nt35510::Nt35510;
use crate::{Blitter, DisplayDriver, InputDevice};
#[cfg(feature = "stm32h747i_disco")]
use embedded_hal::{digital::InputPin, i2c::I2c, i2c::SevenBitAddress};
#[cfg(feature = "stm32h747i_disco")]
use embedded_hal::{digital::OutputPin, pwm::SetDutyCycle};
use rlvgl_core::event::{Event, MAX_TOUCH_POINTS, TouchPoint, TouchState};
use rlvgl_core::widget::{Color, Rect};
#[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
use stm32h7::stm32h747cm7::DMA2D;
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
use stm32h7::stm32h747cm7::{DSIHOST, LTDC};
// SCB no longer needed after MPU WT change; remove import
#[cfg(feature = "semihosting")]
use core::fmt::Write as _;
#[cfg(feature = "semihosting")]
use cortex_m_semihosting::hio;

// Simple SDRAM bump allocator for framebuffer and large blocks.
// Not thread-safe; intended for early boot allocations only.
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
mod sdram_alloc {
    use core::sync::atomic::{AtomicU32, Ordering};

    static BASE: AtomicU32 = AtomicU32::new(0);
    static END: AtomicU32 = AtomicU32::new(0);
    static CUR: AtomicU32 = AtomicU32::new(0);

    pub fn init(base: u32, size: u32) {
        BASE.store(base, Ordering::Relaxed);
        END.store(base.wrapping_add(size), Ordering::Relaxed);
        CUR.store(base, Ordering::Relaxed);
    }

    pub fn alloc(size: usize, align: usize) -> Option<u32> {
        let cur = CUR.load(Ordering::Relaxed);
        let align_m1 = (align as u32).wrapping_sub(1);
        let aligned = (cur.wrapping_add(align_m1)) & !align_m1;
        let new_cur = aligned.wrapping_add(size as u32);
        if new_cur > END.load(Ordering::Relaxed) {
            return None;
        }
        CUR.store(new_cur, Ordering::Relaxed);
        Some(aligned)
    }

    pub fn alloc_bytes(size: usize, align: usize) -> Option<*mut u8> {
        alloc(size, align).map(|addr| addr as *mut u8)
    }
}

/// Reserve a uniquely owned, aligned arena from the board's SDRAM pool.
///
/// The display driver initializes this pool and permanently reserves the two
/// framebuffer banks before this function can return memory. The returned
/// pointer remains valid for the rest of the boot and is intended for a
/// secondary allocator or another long-lived application arena.
#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
pub fn reserve_sdram_arena(size: usize, align: usize) -> Option<*mut u8> {
    sdram_alloc::alloc_bytes(size, align)
}

/// Display driver for the STM32H747I-DISCO board.
///
/// Wraps a [`Blitter`] and configures LTDC/DSI clocks. The actual flush path is
/// still unimplemented and will eventually transfer pixel data over MIPI-DSI.
pub struct Stm32h747iDiscoDisplay<B: Blitter, BL = (), RST = ()> {
    _blitter: B,
    #[cfg(feature = "stm32h747i_disco")]
    backlight: BL,
    #[cfg(feature = "stm32h747i_disco")]
    reset: RST,
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    fb_addr: u32,
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    width: u16,
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    height: u16,
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    _ltdc: LTDC,
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    dsi: DSIHOST,
    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    dma2d: Option<DMA2D>,
    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    staging_pool: [StagingBuf; 3],
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    fb_addr_back: u32,
}

#[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
#[derive(Copy, Clone)]
struct StagingBuf {
    ptr: *mut u8,
    cap: usize,
    in_use: bool,
}

#[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
impl StagingBuf {
    const EMPTY: StagingBuf = StagingBuf {
        ptr: core::ptr::null_mut(),
        cap: 0,
        in_use: false,
    };
}

impl<B: Blitter, BL, RST> Stm32h747iDiscoDisplay<B, BL, RST> {
    /// Reset DMA2D staging pool (mark all buffers free) for a new frame.
    pub fn reset_staging_pool(&mut self) {
        #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
        {
            for buf in &mut self.staging_pool {
                buf.in_use = false;
            }
        }
    }
    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    fn staging_get(&mut self, size: usize) -> Option<(usize, *mut u8)> {
        for (i, buf) in self.staging_pool.iter_mut().enumerate() {
            if !buf.in_use && buf.cap >= size && !buf.ptr.is_null() {
                buf.in_use = true;
                return Some((i, buf.ptr));
            }
        }
        for (i, buf) in self.staging_pool.iter_mut().enumerate() {
            if !buf.in_use {
                let p = sdram_alloc::alloc_bytes(size, 32)?;
                buf.ptr = p;
                buf.cap = size;
                buf.in_use = true;
                return Some((i, buf.ptr));
            }
        }
        None
    }

    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    fn staging_release(&mut self, index: usize) {
        if let Some(buf) = self.staging_pool.get_mut(index) {
            buf.in_use = false;
        }
    }
    /// Create a new display driver, enabling LTDC and DSI clocks and preparing
    /// the panel control pins.
    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    pub fn new(
        blitter: B,
        backlight: BL,
        mut reset: RST,
        ltdc: LTDC,
        dsi: DSIHOST,
        #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
        dma2d: DMA2D,
        #[cfg(feature = "splash")] splash: Option<&[u8]>,
    ) -> Self
    where
        BL: SetDutyCycle,
        RST: OutputPin,
    {
        // D3 SRAM telemetry: write breadcrumbs at 0x3800_0100+ so probe-rs
        // can read them to diagnose how far boot progresses.
        #[inline(always)]
        fn d3(slot: u32, val: u32) {
            // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
            // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
            // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
            // words are reserved by convention, not by the linker, and both regions are
            // CM4-owned in memory.x (see the managed-memory proposal).
            unsafe {
                ((0x3800_0100u32 + slot * 4) as *mut u32).write_volatile(val); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            }
        }
        d3(0, 0xB007_0001); // entered new()

        // Clocks for LTDC/DSI/PLL3 are already enabled by C BSP.
        let _ = reset.set_low();
        let mut disp = Self {
            _blitter: blitter,
            backlight,
            reset,
            fb_addr: 0,
            fb_addr_back: 0,
            width: 0,
            height: 0,
            _ltdc: ltdc,
            dsi,
            #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
            dma2d: Some(dma2d),
            #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
            staging_pool: [StagingBuf::EMPTY; 3],
        };
        disp.set_backlight(0);

        // ── ST BSP reference values for NT35510 480×800 (portrait) ──────────
        // MB1166 Rev A-09: FRD400B25025-A-CTK panel with NT35510 controller
        // Ref: STM32CubeH7 nt35510.h, stm32h747i_discovery_lcd.c
        let width = 480u16;
        let height = 800u16;
        let hsw: u16 = 2; // HSYNC width
        let hbp: u16 = 34; // Horizontal back porch
        let hfp: u16 = 34; // Horizontal front porch
        let vsw: u16 = 120; // VSYNC width
        let vbp: u16 = 150; // Vertical back porch
        let vfp: u16 = 150; // Vertical front porch

        // ── Serial debug helper (UART8 + USART1 VCP dual output) ────────
        fn dbg(s: &str) {
            const U8_ISR: *const u32 = (0x4000_7C00 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U8_TDR: *mut u32 = (0x4000_7C00 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U1_ISR: *const u32 = (0x4001_1000 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U1_TDR: *mut u32 = (0x4001_1000 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            for b in s.bytes() {
                // SAFETY: volatile USART debug output at fixed addresses (always mapped);
                // interleaving with another writer garbles text but cannot corrupt memory.
                unsafe {
                    while U8_ISR.read_volatile() & (1 << 7) == 0 {}
                    U8_TDR.write_volatile(b as u32);
                    while U1_ISR.read_volatile() & (1 << 7) == 0 {}
                    U1_TDR.write_volatile(b as u32);
                }
            }
        }
        fn dbg_hex(val: u32) {
            const U8_ISR: *const u32 = (0x4000_7C00 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U8_TDR: *mut u32 = (0x4000_7C00 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U1_ISR: *const u32 = (0x4001_1000 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const U1_TDR: *mut u32 = (0x4001_1000 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            const HEX: &[u8; 16] = b"0123456789abcdef";
            // SAFETY: volatile USART debug output at fixed addresses (always mapped);
            // interleaving with another writer garbles text but cannot corrupt memory.
            unsafe {
                for i in (0..8).rev() {
                    let nibble = ((val >> (i * 4)) & 0xF) as usize;
                    while U8_ISR.read_volatile() & (1 << 7) == 0 {}
                    U8_TDR.write_volatile(HEX[nibble] as u32);
                    while U1_ISR.read_volatile() & (1 << 7) == 0 {}
                    U1_TDR.write_volatile(HEX[nibble] as u32);
                }
            }
        }

        fn dbg_dec(mut val: u32) {
            if val == 0 {
                dbg("0");
                return;
            }
            let mut buf = [0u8; 10];
            let mut i = 0usize;
            while val > 0 {
                buf[i] = b'0' + (val % 10) as u8;
                val /= 10;
                i += 1;
            }
            while i > 0 {
                i -= 1;
                let ch = buf[i];
                const U8_ISR: *const u32 = (0x4000_7C00 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                const U8_TDR: *mut u32 = (0x4000_7C00 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                const U1_ISR: *const u32 = (0x4001_1000 + 0x1C) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                const U1_TDR: *mut u32 = (0x4001_1000 + 0x28) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                // SAFETY: volatile USART debug output at fixed addresses (always mapped);
                // interleaving with another writer garbles text but cannot corrupt memory.
                unsafe {
                    while U8_ISR.read_volatile() & (1 << 7) == 0 {}
                    U8_TDR.write_volatile(ch as u32);
                    while U1_ISR.read_volatile() & (1 << 7) == 0 {}
                    U1_TDR.write_volatile(ch as u32);
                }
            }
        }

        // PLL3 is now enabled in main.rs after HAL freeze().
        // No LTDC/DSI reset — HAL enable() provides a clean state.
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        unsafe {
            let gcr = (0x5000_1018u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg_hex(gcr);
        }
        dbg(" OK\r\n");

        // ══════════════════════════════════════════════════════════════
        // DSI + LTDC init — adapted command mode for NT35510 480×800
        //
        // Reference: RM0399 Rev 3 §34.14 "Programming procedure"
        //            RM0432 Rev 9 §30.14 (identical DSI IP on L4R9)
        //            STM32CubeH7 stm32h747i_discovery_lcd.c
        //            STM32CubeH7 nt35510.c
        //
        // Register addresses: DSI host 0x5000_0000, LTDC 0x5000_1000,
        //   DSI wrapper 0x5000_0400, PHY regs at CMSIS/PAC offsets
        //   (confirmed matching RM0399 §34.15/§34.16 via memalpha RAG)
        //
        // Step numbering follows RM0399 §34.14.1 procedure overview.
        // ══════════════════════════════════════════════════════════════

        // Step 1 (RM0399 §34.14.1): LTDC timing — panel porch/sync values
        dbg("  [1] pre-timing\r\n");
        disp.configure_ltdc_timing(width, height, hsw, hbp, hfp, vsw, vbp, vfp);
        dbg("  [2] post-timing\r\n");

        // Verify LTDC timing writes stuck (BEFORE GCR enable)
        // Store at 0x24070100 to avoid clobbering main diag block
        // Skip LTDC readback — reading LTDC regs hangs AXI bus.
        // Jump straight to DSI init.
        dbg("  [SKIP readback]\r\n");

        d3(10, 0xD510_0002); // post LTDC timing
        // Step 2 (RM0399 §34.14.1): DSI regulator enable, wait RRS
        // RM0399 §34.16.4 WISR: RRS=bit12, PLLLS=bit8 (PAC confirmed correct)
        disp.dsi
            .wrpcr
            // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
            // RM0399 setting noted on this line.
            .modify(|r, w| unsafe { w.bits(r.bits() | (1 << 24)) }); // REGEN
        {
            let mut tries = 1_000_000u32;
            while !disp.dsi.wisr.read().rrs().bit() {
                tries -= 1;
                if tries == 0 {
                    break;
                }
                cortex_m::asm::nop();
            }
        }

        d3(10, 0xD510_0003); // post regulator
        // Step 3 (RM0399 §34.14.1): DSI PLL — IDF=5, NDIV=100, ODF=0
        // → VCO = (25 MHz / 5) * 2 * 100 = 1000 MHz, PHI = 1000 / 2 = 500 Mbps/lane
        // Lane byte clock = 500 / 8 = 62.5 MHz
        //   HSE = 25 MHz, IDF=5 → ref=5 MHz
        //   NDIV=100 → VCO = 500 MHz → 500 Mbps/lane
        //   Lane byte clock = 500/8 = 62.5 MHz
        disp.dsi.wrpcr.write(|w| {
            w.regen().set_bit();
            w.pllen().set_bit();
            // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
            // RM0399 setting noted on this line.
            unsafe {
                w.idf().bits(5);
                w.ndiv().bits(100);
                w.odf().bits(0);
            }
            w
        });
        {
            let mut tries = 1_000_000u32;
            while !disp.dsi.wisr.read().pllls().bit() {
                tries -= 1;
                if tries == 0 {
                    break;
                }
                cortex_m::asm::nop();
            }
            // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
            // (always mapped); reading has no side effects on memory.
            let wisr = unsafe { (0x5000_040Cu32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  PLL: WISR=");
            dbg_hex(wisr);
            if tries == 0 {
                dbg(" TIMEOUT");
            }
            dbg("\r\n");
        }

        // ══════════════════════════════════════════════════════════════════
        // DSI init — follows ST HAL sequence (HAL_DSI_Init → ConfigAdapted
        // CommandMode → HAL_DSI_Start) exactly to match proven working order.
        // ══════════════════════════════════════════════════════════════════
        const DSI: u32 = 0x5000_0000;

        // Step 4 (RM0399 §34.14.2): D-PHY init — EN, CKE, 2 lanes, PSS wait
        // Step 4a: Enable DSI host FIRST (HAL does this before PHY config)
        disp.dsi.cr.write(|w| w.en().set_bit());

        // Step 4b: TX escape clock divider
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.ccr.write(|w| unsafe { w.bits(4) }); // TXECKDIV = 4

        // Step 4c: Enable D-PHY — DEN and CKE separately (HAL order)
        disp.dsi.pctlr.modify(|_, w| w.den().set_bit());
        disp.dsi.pctlr.modify(|_, w| w.cke().set_bit());

        // Step 4d: Configure number of lanes
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.pconfr.write(|w| unsafe {
            w.nl()
                .bits(1) // 2 lanes
                .sw_time()
                .bits(0x28)
        });

        // Step 4e: Wait for PHY lane stop state (HAL waits for PSS0+PSS1+PSSC)
        // PSR at offset 0xB0 (CMSIS): PSS0=bit1, PSS1=bit2, PSSC=bit3...
        // Actually PAC PSR — let me use raw read
        {
            let psr_addr = (DSI + 0xB0) as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let mut tries = 1_000_000u32;
            // For 2 lanes: wait for PSS0 (bit 1) + PSS1 (bit 2) + PSSC (bit 3) = 0x0E
            loop {
                // SAFETY: volatile read of DSI PSR (PHY status) through a fixed-address
                // pointer; read-only.
                let psr = unsafe { psr_addr.read_volatile() };
                if psr & 0x0E == 0x0E {
                    break;
                }
                tries -= 1;
                if tries == 0 {
                    dbg("  PSR timeout! PSR=");
                    // SAFETY: as above; volatile read of DSI PSR for the timeout report.
                    dbg_hex(unsafe { psr_addr.read_volatile() });
                    dbg("\r\n");
                    break;
                }
                cortex_m::asm::nop();
            }
        }

        // Step 4f: UIX4 — set bit period in WPCR0
        // UIX4 = 4000000 * IDF * (1 << ODF) / (HSE_kHz * NDIV) = 8
        disp.dsi
            .wpcr0
            // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
            // RM0399 setting noted on this line.
            .modify(|r, w| unsafe { w.bits((r.bits() & !0x3F) | 8) });

        // Step 4g: Disable DSI host (HAL does this after PHY init!)
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.cr.write(|w| unsafe { w.bits(0) }); // CR.EN=0

        // Step 4h: Configure CLCR with DPCC + ACR (automatic clock lane control)
        // HAL does this WHILE DSI IS DISABLED
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.clcr.write(|w| unsafe {
            w.bits(0x03) // DPCC=1 (bit 0) + ACR=1 (bit 1)
        });
        d3(10, 0xD510_0005); // post PHY init
        dbg("  PHY init done (CLCR=0x03 ACR+DPCC)\r\n");

        // Step 5 (RM0399 §34.14.3): Lane timings (while DSI disabled)
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.cltcr.write(|w| unsafe { w.bits((50 << 16) | 50) });
        disp.dsi
            .dltcr
            // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
            // RM0399 setting noted on this line.
            .write(|w| unsafe { w.bits((15 << 24) | (50 << 16) | 50) });

        // Step 6 (RM0399 §34.14.4): Flow control — ETTXE + BTAE + ECCRXE
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.pcr.write(|w| unsafe { w.bits(0x15) }); // ETTXE + BTAE + ECCRXE

        // Step 7 (RM0399 §34.14.5): DSI Host LTDC interface — VCID=0, RGB888
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.lvcidr.write(|w| unsafe { w.vcid().bits(0) });
        // Color coding: RGB888, loosely packed
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.lcolcr.write(|w| unsafe { w.bits((1 << 8) | 5) }); // LPE + COLC=5
        // Polarity: match LTDC GCR defaults
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.lpcr.write(|w| unsafe { w.bits(0x00) });

        // Step 8 (RM0399 §34.14.6): Video mode timing — needed even for
        // adapted cmd mode per ST HAL (sets DSI packet sizing)
        let lane_byte_clk: u32 = 62500; // kHz
        let pixel_clk: u32 = 32000; // kHz
        let total_pixels = (hsw as u32) + (hbp as u32) + (width as u32) + (hfp as u32);
        let hsa_dsi = (hsw as u32) * lane_byte_clk / pixel_clk;
        let hbp_dsi = (hbp as u32) * lane_byte_clk / pixel_clk;
        let hline_dsi = total_pixels * lane_byte_clk / pixel_clk;
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        unsafe {
            disp.dsi.vhsacr.write(|w| w.hsa().bits(hsa_dsi as u16));
            disp.dsi.vhbpcr.write(|w| w.hbp().bits(hbp_dsi as u16));
            disp.dsi.vlcr.write(|w| w.hline().bits(hline_dsi as u16));
            disp.dsi.vvsacr.write(|w| w.vsa().bits(vsw));
            disp.dsi.vvbpcr.write(|w| w.vbp().bits(vbp));
            disp.dsi.vvfpcr.write(|w| w.vfp().bits(vfp));
            disp.dsi.vvacr.write(|w| w.va().bits(height));
        }
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.vpcr.write(|w| unsafe { w.vpsize().bits(width) });
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.vccr.write(|w| unsafe { w.bits(0) });
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.vnpcr.write(|w| unsafe { w.bits(0xFFF) });
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.vmcr.write(|w| unsafe {
            w.bits(
                (0b10 << 0)
                    | (1 << 8)
                    | (1 << 9)
                    | (1 << 10)
                    | (1 << 11)
                    | (1 << 12)
                    | (1 << 13)
                    | (1 << 15),
            )
        });
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.lpmcr.write(|w| unsafe { w.bits((64 << 16) | 64) });

        // Step 9 (RM0399 §34.14.7): Adapted command mode config
        // Provenance: RM0399 Rev 3 pp. 981–988, ST HAL
        //   HAL_DSI_ConfigAdaptedCommandMode() equivalent.
        // MCR.CMDM=1 (default)
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.lccr.write(|w| unsafe { w.bits(width as u32) });

        // Configure PJ2 as DSI_TE (AF13)
        // SAFETY: GPIOJ register access at its fixed address to route PJ2 to
        // DSI_TE (AF13); single-threaded init, GPIOJ clock enabled.
        unsafe {
            let gpioj: u32 = 0x5802_2400;
            let moder = (gpioj as *mut u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (gpioj as *mut u32).write_volatile((moder & !(3u32 << 4)) | (2u32 << 4)); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let afrl = ((gpioj + 0x20) as *mut u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((gpioj + 0x20) as *mut u32).write_volatile((afrl & !(0xFu32 << 8)) | (13u32 << 8)); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
        dbg("  PJ2 = DSI_TE (AF13)\r\n");

        // WCFGR: adapted command mode + external TE + auto refresh
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.wcfgr.write(|w| unsafe {
            w.bits(
                (1 << 0)    // DSIM = 1 (adapted command mode)
                | (5 << 1)  // COLMUX = 5 (RGB888)
                | (1 << 4)  // TESRC = 1 (external TE pin)
                | (1 << 6), // AR = 1 (automatic refresh)
            )
        });
        // CMCR: TEARE=1 for TE handshake
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.cmcr.write(|w| unsafe { w.bits(1) }); // TEARE only
        // Enable TE + End-of-Refresh interrupts
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.wier.write(|w| unsafe { w.bits(0x03) }); // TEIE + ERIE

        // Step 10 (RM0399 §34.14.1 step 12): HAL_DSI_Start —
        // re-enable DSI host + wrapper after adapted cmd mode config.
        disp.dsi.cr.write(|w| w.en().set_bit());
        disp.dsi.wcr.write(|w| w.dsien().set_bit());
        cortex_m::asm::delay(2_000_000);
        d3(10, 0xD510_0008); // post DSI host+wrapper enable
        dbg("  DSI host+wrapper enabled (HAL sequence)\r\n");

        // Step 13 (RM0399 §34.14.1 step 13): Reset panel and send
        // NT35510 init commands via DCS over LP mode.
        // Enable LP command transmission in CMCR for DCS writes.
        disp.dsi.cmcr.write(|w| {
            w.dlwtx()
                .set_bit() // DCS long write in LP
                .dsw1tx()
                .set_bit() // DCS short write 1p in LP
                .dsw0tx()
                .set_bit() // DCS short write 0p in LP
                .glwtx()
                .set_bit() // Generic long write in LP
                .gsw2tx()
                .set_bit() // Generic short write 2p in LP
                .gsw1tx()
                .set_bit() // Generic short write 1p in LP
                .gsw0tx()
                .set_bit() // Generic short write 0p in LP
        });
        disp.reset_panel();
        cortex_m::asm::delay(4_000_000);
        let panel_ok = Nt35510::init(&mut disp.dsi);
        d3(10, 0xD510_000A); // post NT35510 init
        dbg("  NT35510 init: ");
        dbg(if panel_ok { "ok" } else { "FAIL" });
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        let gpsr = unsafe { (0x5000_0074u32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        dbg(" GPSR=");
        dbg_hex(gpsr);
        dbg("\r\n");
        // Clear LP command overrides — adapted cmd mode takes over.
        // Keep TEARE=1 (bit 0) for TE handshake in adapted command mode.
        // SAFETY: raw PAC write to the DSI host that `disp` owns; the value is the
        // RM0399 setting noted on this line.
        disp.dsi.cmcr.write(|w| unsafe { w.bits(1) }); // TEARE=1 only

        // ── SDRAM framebuffer allocation ────────────────────────────────────
        d3(1, 0xB007_0002); // pre-SDRAM init
        let fb = Self::init_sdram();
        d3(2, 0xB007_0003); // post-SDRAM init
        sdram_alloc::init(fb, 32 * 1024 * 1024);

        // Place front and back buffers in DIFFERENT SDRAM internal banks
        // to eliminate row conflicts between LTDC reads and CPU/DMA2D writes.
        // IS42S32800J bank mapping (NC=9, NR=12, 32-bit):
        //   Bank 0: 0xD000_0000  Bank 1: 0xD080_0000
        //   Bank 2: 0xD100_0000  Bank 3: 0xD180_0000
        let fb_addr = fb; // Bank 0
        let fb_back = fb + 0x0080_0000; // Bank 1
        let fb_bytes = (width as usize) * (height as usize) * 4; // ARGB8888
        disp.fb_addr = fb_addr;
        disp.fb_addr_back = fb_back;

        // AXI interconnect QoS — base 0x5100_0000, INIx_READ_QOS = 0x41100 + 0x1000*x
        // RM0399 §2.1: INI2=CM7, INI4=MDMA, INI5=DMA2D, INI6=LTDC
        // LTDC needs highest read priority to keep its line FIFO fed.
        // DMA2D gets moderate priority so starfield blits don't starve LTDC.
        // SAFETY: AXI interconnect QoS registers (GPV) at fixed RM0399 addresses;
        // single-threaded init.
        unsafe {
            (0x5104_7100u32 as *mut u32).write_volatile(0xF); // INI6 LTDC read QoS = max // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5104_7104u32 as *mut u32).write_volatile(0x4); // INI6 LTDC write QoS = low // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5104_6100u32 as *mut u32).write_volatile(0x4); // INI5 DMA2D read QoS = moderate // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5104_6104u32 as *mut u32).write_volatile(0x4); // INI5 DMA2D write QoS = moderate // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
        // Advance allocator past both reserved banks
        let _ = sdram_alloc::alloc(0x0100_0000, 1); // reserve Banks 0+1 (16 MB)
        disp.width = width;
        disp.height = height;
        Self::configure_mpu_sdram_writethrough(0xD000_0000, 32 * 1024 * 1024);
        d3(3, 0xB007_0004); // post-MPU SDRAM config
        // Quick SDRAM smoke test: write/read one word
        // SAFETY: `fb_addr`/`fb_back` are `fb_bytes` SDRAM allocations from
        // `sdram_alloc`, used by nothing else during init; offsets stay below
        // `fb_bytes`.
        unsafe {
            let test_addr = (fb_addr as *mut u32).add(0x1000); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            test_addr.write_volatile(0xCAFE_BABE);
            cortex_m::asm::dsb();
            let rb = test_addr.read_volatile();
            d3(4, rb); // should be 0xCAFE_BABE if SDRAM works
        }

        // Fill BOTH framebuffers: splash if provided, otherwise solid black.
        #[cfg(feature = "splash")]
        let splash_ok = splash
            .and_then(|blob| {
                let (w, h, pal_bytes, stream) = rlvgl_decomp::parse_rle_blob(blob).ok()?;
                if (w as usize) * (h as usize) * 4 != fb_bytes {
                    return None;
                }
                let pal_count = pal_bytes.len() / 2;
                let mut palette = [0u16; 192];
                for i in 0..pal_count {
                    palette[i] = u16::from_le_bytes([pal_bytes[i * 2], pal_bytes[i * 2 + 1]]);
                }

                // Decode into front buffer
                // SAFETY: `fb_addr`/`fb_back` are `fb_bytes` SDRAM allocations from
                // `sdram_alloc`, used by nothing else during init; offsets stay below
                // `fb_bytes`.
                let fb0 = unsafe { core::slice::from_raw_parts_mut(fb_addr as *mut u8, fb_bytes) };
                rlvgl_decomp::decode_argb_into(
                    w as usize,
                    h as usize,
                    &palette[..pal_count],
                    stream,
                    fb0,
                )
                .ok()?;
                // Decode into back buffer
                // SAFETY: `fb_addr`/`fb_back` are `fb_bytes` SDRAM allocations from
                // `sdram_alloc`, used by nothing else during init; offsets stay below
                // `fb_bytes`.
                let fb1 = unsafe { core::slice::from_raw_parts_mut(fb_back as *mut u8, fb_bytes) };
                rlvgl_decomp::decode_argb_into(
                    w as usize,
                    h as usize,
                    &palette[..pal_count],
                    stream,
                    fb1,
                )
                .ok()?;
                cortex_m::asm::dsb();
                Some(())
            })
            .is_some();
        #[cfg(not(feature = "splash"))]
        let splash_ok = false;
        if !splash_ok {
            // Fill both buffers with solid black
            // SAFETY: `fb_addr`/`fb_back` are `fb_bytes` SDRAM allocations from
            // `sdram_alloc`, used by nothing else during init; offsets stay below
            // `fb_bytes`.
            unsafe {
                let total_pixels = (width as usize) * (height as usize);
                for i in 0..total_pixels {
                    (fb_addr as *mut u32).add(i).write_volatile(0xFF00_0000); // black // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                    (fb_back as *mut u32).add(i).write_volatile(0xFF00_0000); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                }
                cortex_m::asm::dsb();
            }
        }
        // Ensure all framebuffer writes are globally visible to LTDC DMA
        // before configuring the layer to read from this address.
        cortex_m::asm::dsb();
        cortex_m::asm::isb();

        d3(5, if splash_ok { 0x5F1A_0001 } else { 0x5F1A_0000 }); // splash result
        dbg("  FB filled: ");
        dbg_hex(fb_addr);
        dbg(if splash_ok { " (splash)" } else { " (solid)" });
        dbg(" (");
        dbg_hex((width as u32) * (height as u32));
        dbg(" px)\r\n");

        // Readback a few FB pixels for telemetry
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            d3(6, (fb_addr as *const u32).read_volatile()); // pixel[0] // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            d3(7, (fb_addr as *const u32).add(256).read_volatile()); // pixel[256] // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            d3(8, (fb_addr as *const u32).add(480).read_volatile()); // pixel[480] (row 1) // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }

        // Step 14: Setup LTDC layer with SDRAM framebuffer
        disp.setup_ltdc_layer(fb_addr, width, height);

        // Readback layer regs BEFORE GCR enable (no aliasing yet)
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            let l1cr = (0x5000_1084u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cfbar = (0x5000_10ACu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cfblr = (0x5000_10B0u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cfblnr = (0x5000_10B4u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let pfcr = (0x5000_1094u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  L1 pre-en: CR=");
            dbg_hex(l1cr);
            dbg(" CFBAR=");
            dbg_hex(cfbar);
            dbg(" CFBLR=");
            dbg_hex(cfblr);
            dbg(" CFBLNR=");
            dbg_hex(cfblnr);
            dbg(" PFCR=");
            dbg_hex(pfcr);
            dbg("\r\n");
            // Store at 0x24070120
            (0x2407_0120u32 as *mut u32).write_volatile(0xBEEF_0002); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_0124u32 as *mut u32).write_volatile(l1cr); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_0128u32 as *mut u32).write_volatile(cfbar); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_012Cu32 as *mut u32).write_volatile(cfblr); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_0130u32 as *mut u32).write_volatile(cfblnr); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_0134u32 as *mut u32).write_volatile(pfcr); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }

        #[cfg(feature = "sdram_ramtest")]
        {
            let _ = sdram_alloc::alloc(fb_bytes, 64)
                .map(|addr| Self::fill_smpte_bars_rgb565(addr as *mut u16, width, height));
        }

        // Verify all layer registers before LTDCEN (no aliasing yet)
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            let l1_cr = (0x5000_1084u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_whpcr = (0x5000_1088u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_wvpcr = (0x5000_108Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_pfcr = (0x5000_1094u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_cacr = (0x5000_1098u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_bfcr = (0x5000_10A0u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_cfbar = (0x5000_10ACu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_cfblr = (0x5000_10B0u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let l1_cfblnr = (0x5000_10B4u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let sscr = (0x5000_1008u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let bpcr = (0x5000_100Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let awcr = (0x5000_1010u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let twcr = (0x5000_1014u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let gcr = (0x5000_1018u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            // Store comprehensive pre-LTDCEN dump at 0x24070140
            let base_dump: u32 = 0x2407_0140;
            let dump_vals: [u32; 16] = [
                0xBEEF_0003, // sentinel
                l1_cr,
                l1_whpcr,
                l1_wvpcr,
                l1_pfcr,
                l1_cacr,
                l1_bfcr,
                l1_cfbar,
                l1_cfblr,
                l1_cfblnr,
                sscr,
                bpcr,
                awcr,
                twcr,
                gcr,
                0xBEEF_EEEE, // end
            ];
            for (i, &v) in dump_vals.iter().enumerate() {
                ((base_dump + i as u32 * 4) as *mut u32).write_volatile(v); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            }
            dbg("  pre-LTDCEN: L1CR=");
            dbg_hex(l1_cr);
            dbg(" CFBAR=");
            dbg_hex(l1_cfbar);
            dbg(" CFBLR=");
            dbg_hex(l1_cfblr);
            dbg(" GCR=");
            dbg_hex(gcr);
            dbg("\r\n");
        }

        // Step 15: Enable LTDC, then start DSI wrapper bridge.
        // Use write (not modify) to ensure GCR polarity bits are all 0
        // (HSPOL=0, VSPOL=0, DEPOL=0, PCPOL=0) matching LPCR=0x00.
        // Raw write — PAC gcr.write() starts from 0 and may not set LTDCEN correctly
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe { (0x5000_1018 as *mut u32).write_volatile(0x0000_2221) }; // GCR reset val + LTDCEN // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe { (0x5000_1024 as *mut u32).write_volatile(1) }; // SRCR.IMR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        cortex_m::asm::dsb();
        // RM0399 §34.5: DSI host waits for the first VSYNC active
        // transition to start video mode.  Let LTDC run for at least
        // one full frame (~14ms at 32 MHz pixel clock, 840×512 total)
        // so it is generating periodic VSYNC before we bridge.
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        let gcr = unsafe { (0x5000_1018u32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        let l1cr = unsafe { (0x5000_1084u32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        let cfbar = unsafe { (0x5000_10ACu32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        dbg("  LTDC: GCR=");
        dbg_hex(gcr);
        dbg(" L1CR=");
        dbg_hex(l1cr);
        dbg(" CFBAR=");
        dbg_hex(cfbar);
        dbg(" fb=");
        dbg_hex(fb_addr);
        dbg("\r\n");

        // Extended layer register readback
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            let whpcr = (0x5000_1088u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let wvpcr = (0x5000_108Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let pfcr = (0x5000_1094u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cacr = (0x5000_1098u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cfblr = (0x5000_10B0u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cfblnr = (0x5000_10B4u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  L1: WHPCR=");
            dbg_hex(whpcr);
            dbg(" WVPCR=");
            dbg_hex(wvpcr);
            dbg(" PFCR=");
            dbg_hex(pfcr);
            dbg("\r\n");
            dbg("  L1: CACR=");
            dbg_hex(cacr);
            dbg(" CFBLR=");
            dbg_hex(cfblr);
            dbg(" CFBLNR=");
            dbg_hex(cfblnr);
            dbg("\r\n");

            // Framebuffer content: first 4 pixels (ARGB8888)
            dbg("  FB[0..3]: ");
            for i in 0..4u32 {
                let px = ((fb_addr + i * 4) as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                dbg_hex(px);
                dbg(" ");
            }
            dbg("\r\n");

            // DSI state
            let wcfgr = (0x5000_0400u32 as *const u32).read_volatile(); // wrapper WCFGR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let wcr = (0x5000_0404u32 as *const u32).read_volatile(); // wrapper WCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cmcr = (0x5000_0068u32 as *const u32).read_volatile(); // host CMCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let mcr = (0x5000_0004u32 as *const u32).read_volatile(); // host CR (EN) // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  DSI: WCFGR=");
            dbg_hex(wcfgr);
            dbg(" WCR=");
            dbg_hex(wcr);
            dbg(" CMCR=");
            dbg_hex(cmcr);
            dbg(" CR=");
            dbg_hex(mcr);
            dbg("\r\n");

            // LTDC timing readback
            let sscr = (0x5000_1008u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let bpcr = (0x5000_100Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let awcr = (0x5000_1010u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let twcr = (0x5000_1014u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  TIM: SSCR=");
            dbg_hex(sscr);
            dbg(" BPCR=");
            dbg_hex(bpcr);
            dbg("\r\n");
            dbg("  TIM: AWCR=");
            dbg_hex(awcr);
            dbg(" TWCR=");
            dbg_hex(twcr);
            dbg("\r\n");

            // ── SRAM diagnostic dump at 0x24070000 (probe-rs readable) ──
            // Layout: [sentinel, GCR, L1CR, CFBAR, fb_addr,
            //          WHPCR, WVPCR, PFCR, CACR, CFBLR, CFBLNR,
            //          WCFGR, WCR, CMCR, CR,
            //          SSCR, BPCR, AWCR, TWCR,
            //          FB[0], FB[1], FB[2], FB[3],
            //          WISR, VMCCR, PHYSTS, end_sentinel]
            let base: u32 = 0x2407_0000;
            let vals: [u32; 27] = [
                0xD1A6_0000, // sentinel: "DIAG"
                gcr,
                l1cr,
                cfbar,
                fb_addr,
                whpcr,
                wvpcr,
                pfcr,
                cacr,
                cfblr,
                cfblnr,
                wcfgr,
                wcr,
                cmcr,
                mcr,
                sscr,
                bpcr,
                awcr,
                twcr,
                ((fb_addr) as *const u32).read_volatile(), // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                ((fb_addr + 4) as *const u32).read_volatile(), // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                ((fb_addr + 8) as *const u32).read_volatile(), // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                ((fb_addr + 12) as *const u32).read_volatile(), // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                0,
                0,
                0,           // placeholders for post-LTDCEN WISR/VMCCR/PHYSTS
                0xD1A6_FFFF, // end sentinel
            ];
            for (i, &v) in vals.iter().enumerate() {
                ((base + i as u32 * 4) as *mut u32).write_volatile(v); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            }
        }
        cortex_m::asm::delay(8_000_000); // ~20ms at 400 MHz

        // WCR LTDCEN in adapted command mode is a PULSE — it triggers one
        // frame transfer then auto-clears. The present() re-pulses each frame.
        // In the ST HAL, LTDCEN is indeed toggled per-refresh in adapted mode.
        disp.dsi.wcr.modify(|_, w| w.ltdcen().set_bit());
        cortex_m::asm::dsb();
        cortex_m::asm::delay(8_000_000); // let first frame complete

        // DWT-timed EoR probe: measure LTDC scan duration for one full frame.
        // Sequence: clear ERIF → pulse LTDCEN → poll ERIF → timestamp delta.
        // SAFETY: core debug (DEMCR, DWT) and DSI/LTDC registers at fixed
        // addresses; enabling the cycle counter and pulsing LTDCEN touch no memory.
        unsafe {
            // Ensure DWT CYCCNT is running (may not be enabled yet).
            // DEMCR.TRCENA (bit 24) must be set before DWT registers work.
            let demcr = (0xE000_EDFCu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0xE000_EDFCu32 as *mut u32).write_volatile(demcr | (1 << 24)); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0xE000_1FB0u32 as *mut u32).write_volatile(0xC5AC_CE55); // LAR unlock // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let ctrl = (0xE000_1000u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0xE000_1000u32 as *mut u32).write_volatile(ctrl | 1); // CYCCNTENA // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0xE000_1004u32 as *mut u32).write_volatile(0); // reset CYCCNT // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();

            // Clear stale flags
            (0x5000_0410u32 as *mut u32).write_volatile(0x03); // CERIF + CTEIF // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();

            // Verify DWT is counting
            let cyc_a = (0xE000_1004u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::delay(1000);
            let cyc_b = (0xE000_1004u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  DWT check: ");
            dbg_dec(cyc_b.wrapping_sub(cyc_a));
            dbg(" cyc\r\n");

            // Measure single-frame scan time:
            // 1. Temporarily disable auto-refresh (AR=0) so only our manual
            //    LTDCEN pulse triggers a frame.
            // 2. Wait for any in-flight transfer to finish.
            // 3. Clear ERIF, pulse LTDCEN, measure time to ERIF.
            // 4. Re-enable AR.
            let wcfgr = (0x5000_0400u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5000_0400u32 as *mut u32).write_volatile(wcfgr & !(1 << 6)); // AR=0 // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();
            cortex_m::asm::delay(16_000_000); // 40ms — let any in-flight frame finish
            (0x5000_0410u32 as *mut u32).write_volatile(0x03); // clear ERIF+TEIF // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();

            let wisr_pre = (0x5000_040Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  pre-pulse WISR: ");
            dbg_hex(wisr_pre);
            dbg("\r\n");

            // Single manual LTDCEN pulse
            (0x5000_0404u32 as *mut u32).write_volatile(0x0C); // DSIEN+LTDCEN // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();

            let t0 = (0xE000_1004u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let mut timeout = 20_000_000u32;
            while timeout > 0 {
                let sr = (0x5000_040Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                if sr & 0x02 != 0 {
                    break;
                }
                timeout -= 1;
            }
            let t1 = (0xE000_1004u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let elapsed = t1.wrapping_sub(t0);
            let wisr_post = (0x5000_040Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            dbg("  EoR: ");
            if timeout == 0 {
                dbg("TIMEOUT ");
            }
            dbg_dec(elapsed / 400);
            dbg("us (");
            dbg_dec(elapsed);
            dbg(" cyc)");
            dbg(" WISR=");
            dbg_hex(wisr_post);
            dbg("\r\n");

            // Restore AR and clear flags
            (0x5000_0400u32 as *mut u32).write_volatile(wcfgr); // restore AR=1 // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5000_0410u32 as *mut u32).write_volatile(0x03); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();
        }
        // Read WISR from wrapper (safe — wrapper regs don't hang debug port)
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        let wisr = unsafe { (0x5000_040Cu32 as *const u32).read_volatile() }; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        dbg("  post-LTDCEN: WISR=");
        dbg_hex(wisr);
        dbg("\r\n");
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            (0x2407_0060u32 as *mut u32).write_volatile(wisr); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x2407_0064u32 as *mut u32).write_volatile(0xAA55_AA55); // done marker // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }

        // Backlight on
        #[allow(clippy::arithmetic_side_effects)]
        {
            let max = disp.backlight.max_duty_cycle();
            let target = max / 2;
            let step = core::cmp::max(1, target / 20);
            let mut lvl = 0u16;
            while lvl < target {
                let _ = disp.backlight.set_duty_cycle(lvl);
                cortex_m::asm::delay(500_000);
                lvl = lvl.saturating_add(step);
            }
            let _ = disp.backlight.set_duty_cycle(target);
        }
        disp
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    #[allow(clippy::too_many_arguments)] // one parameter per LTDC timing field
    fn configure_ltdc_timing(
        &mut self,
        width: u16,
        height: u16,
        hsw: u16,
        hbp: u16,
        hfp: u16,
        vsw: u16,
        vbp: u16,
        vfp: u16,
    ) {
        let vsh = vsw;
        let hswm1 = (hsw.saturating_sub(1)) as u32;
        let vshm1 = (vsh.saturating_sub(1)) as u32;
        let ahbp = (hsw as u32 + hbp as u32).saturating_sub(1);
        let avbp = (vsh as u32 + vbp as u32).saturating_sub(1);
        let aaw = (hsw as u32 + hbp as u32 + width as u32).saturating_sub(1);
        let aah = (vsh as u32 + vbp as u32 + height as u32).saturating_sub(1);
        let totalw = (hsw as u32 + hbp as u32 + width as u32 + hfp as u32).saturating_sub(1);
        let totalh = (vsh as u32 + vbp as u32 + height as u32 + vfp as u32).saturating_sub(1);

        // RM0399 §33.7.1–4: bits 27:16 = horizontal, bits 10:0 = vertical
        // Raw writes — PAC LTDC struct has wrong offsets (missing initial padding)
        const LTDC: u32 = 0x5000_1000;
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe {
            ((LTDC + 0x08) as *mut u32).write_volatile((hswm1 << 16) | vshm1); // SSCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((LTDC + 0x0C) as *mut u32).write_volatile((ahbp << 16) | avbp); // BPCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((LTDC + 0x10) as *mut u32).write_volatile((aaw << 16) | aah); // AWCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((LTDC + 0x14) as *mut u32).write_volatile((totalw << 16) | totalh); // TWCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((LTDC + 0x2C) as *mut u32).write_volatile(0); // BCCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
    }
    #[cfg(feature = "stm32h747i_disco")]
    fn set_backlight(&mut self, level: u16)
    where
        BL: SetDutyCycle,
    {
        let _ = self.backlight.set_duty_cycle(level);
    }

    #[cfg(feature = "stm32h747i_disco")]
    fn reset_panel(&mut self)
    where
        RST: OutputPin,
    {
        let _ = self.reset.set_low();
        cortex_m::asm::delay(4_000_000); // ~10ms at 400 MHz
        let _ = self.reset.set_high();
        cortex_m::asm::delay(4_000_000); // ~10ms recovery
    }
    /// Public helper to adjust backlight duty cycle.
    pub fn set_brightness(&mut self, level: u16)
    where
        BL: SetDutyCycle,
    {
        let _ = self.backlight.set_duty_cycle(level);
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    fn setup_ltdc_layer(&mut self, fb: u32, width: u16, height: u16) {
        let pitch = (width as u32) * 4; // ARGB8888 bytes/line
        // Must match timing values from new() — NT35510 480×800 portrait
        let hsw: u32 = 2;
        let hbp: u32 = 34;
        let vsw: u32 = 120;
        let vbp: u32 = 150;
        let x0 = hsw + hbp; // = BPCR.AHBP + 1
        let x1 = x0 + (width as u32) - 1;
        let y0 = vsw + vbp; // = BPCR.AVBP + 1
        let y1 = y0 + (height as u32) - 1;
        // ALL raw writes — PAC LAYER struct has wrong offsets for CFBAR+
        // due to missing reserved padding (RM0399 §33.7).
        // Layer 1 base = LTDC(0x50001000) + 0x84
        const L1: u32 = 0x5000_1084;
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe {
            ((L1 + 0x04) as *mut u32).write_volatile((x1 << 16) | x0); // WHPCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x08) as *mut u32).write_volatile((y1 << 16) | y0); // WVPCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x10) as *mut u32).write_volatile(0); // PFCR = ARGB8888 // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x14) as *mut u32).write_volatile(255); // CACR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x1C) as *mut u32).write_volatile(0x0405); // BFCR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x28) as *mut u32).write_volatile(fb); // CFBAR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            // CFBLR: bits[28:16]=CFBP (pitch), bits[12:0]=CFBLL (line length + 3)
            ((L1 + 0x2C) as *mut u32).write_volatile((pitch << 16) | (pitch + 3)); // CFBLR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1 + 0x30) as *mut u32).write_volatile(height as u32); // CFBLNR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            // Enable layer (CR bit 0 = LEN)
            let cr = ((L1) as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ((L1) as *mut u32).write_volatile(cr | 1); // CR.LEN // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe { (0x5000_1024 as *mut u32).write_volatile(1) } // SRCR.IMR; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    #[cfg(feature = "experimental_dsi_host")]
    fn configure_dsi_video_mode(&mut self, _width: u16, _height: u16) {
        // Minimal configuration: set virtual channel and color coding to RGB565.
        // Full video mode timing/setup TBD.
        unsafe {
            // Virtual Channel ID = 0
            self.dsi.lvcidr.write(|w| w.vcid().bits(0));
            // Color coding: RGB565 (COLC = 0x5)
            self.dsi.lcolcr.write(|w| w.colc().bits(0x5));
            // Low-power: disable for HS video path by default
            // self.dsi.lpmcr.write(|w| w.bits(0));
            // Program basic video timings (units TBD; placeholder maps pixel counts)
            let hsw: u32 = 20;
            let hbp: u32 = 140;
            let hfp: u32 = 20;
            let vsw: u32 = 4;
            let vbp: u32 = 34;
            let vfp: u32 = 10;
            let vact: u32 = _height as u32;
            let hact: u32 = _width as u32;
            let hline: u32 = hsw + hbp + hact + hfp;
            // Vertical
            self.dsi.vvsacr.write(|w| w.vsa().bits(vsw as u16));
            self.dsi.vvbpcr.write(|w| w.vbp().bits(vbp as u16));
            self.dsi.vvfpcr.write(|w| w.vfp().bits(vfp as u16));
            self.dsi.vvacr.write(|w| w.va().bits(vact as u16));
            // Horizontal
            self.dsi.vhsacr.write(|w| w.hsa().bits(hsw as u16));
            self.dsi.vhbpcr.write(|w| w.hbp().bits(hbp as u16));
            self.dsi.vlcr.write(|w| w.hline().bits(hline as u16));
        }
        // Attempt DSI host/wrapper enable sequence (scaffold; PLL values TBD)
        let _ = self.enable_dsi_host_2lane_60hz();
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    #[cfg(not(feature = "experimental_dsi_host"))]
    #[allow(dead_code)] // stub pending experimental_dsi_host feature
    fn configure_dsi_video_mode(&mut self, _width: u16, _height: u16) {
        // DSI enable sequence is experimental and disabled by default to avoid wedging
        // the bus during bring-up.
        let _ = (_width, _height);
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    #[cfg(feature = "experimental_dsi_host")]
    fn enable_dsi_host_2lane_60hz(&mut self) -> bool {
        // NOTE: This is a scaffold for the host enable sequence. Exact PLL and
        // wrapper configuration values depend on reference clock and desired
        // lane byte clock. We keep this guarded and minimal to avoid illegal
        // state transitions until tuned.
        unsafe {
            let dsi = &self.dsi;
            // Target: 2 data lanes, ~60 Hz for 800x480 RGB565
            // Throughput estimate:
            //   HLINE = HSA+HBP+HACT+HFP = 20+140+800+20 = 980
            //   VLINE = VSA+VBP+VACT+VFP = 4+34+480+10 = 528
            //   Bits/frame ≈ HACT*VACT*16 = 800*480*16 = 6.144 Mbits (active)
            //   With porch/sync overhead, provision ~250 Mbps per lane (2 lanes => ~500 Mbps total)
            // Choose lane byte clock ≈ 31.25 MHz (bit clock 250 Mbps).
            // DSI Wrapper PLL (assume HSE=25 MHz): VCO = (HSE/IDF)*NDIV; ByteClk = VCO / 2^ODF
            // Pick IDF=5, NDIV=50 => VCO=250 MHz; ODF=3 (/8) => ByteClk=31.25 MHz → 250 Mbps per lane.
            const WRPCR_REGEN: u32 = 1 << 24; // Regulator enable
            const WRPCR_PLLEN: u32 = 1 << 0; // PLL enable
            // IDF/NDIV/ODF positions TBD; conservative defaults below
            const WRPCR_IDF_POS: u32 = 8;
            const WRPCR_NDIV_POS: u32 = 16;
            const WRPCR_ODF_POS: u32 = 2;

            const WCFGR_DSIM: u32 = 0; // DPI input mode (vs. command)
            const WCFGR_COLMUX_RGB565: u32 = 0x5 << 1; // Color coding bits

            const WCR_DSIEN: u32 = 1 << 3; // Wrapper enable

            const PCTLR_CKE: u32 = 1 << 2; // Clock lane enable
            const PCTLR_DEN: u32 = 1 << 1; // Data lanes enable

            const CLCR_DPCC: u32 = 1 << 1; // Data lanes in HS
            const CLCR_DPCC_CLK: u32 = 1 << 0; // Clock lane in HS

            const VMCR_VMT_NB_SYNC: u32 = 0b01 << 0; // Non-burst with sync pulses
            const VMCR_VMEN: u32 = 1 << 1; // Video mode enable

            // 1) Configure PLL (placeholder divisors for bring-up)
            let idf = 5u32; // input division factor (HSE/5 = 5 MHz)
            let ndiv = 50u32; // multiplication factor (→ 250 MHz VCO)
            let odf = 3u32; // output division factor (/8 → 31.25 MHz byte clk)
            let wrpcr = WRPCR_REGEN
                | ((idf & 0x0F) << WRPCR_IDF_POS)
                | ((ndiv & 0x7F) << WRPCR_NDIV_POS)
                | ((odf & 0x03) << WRPCR_ODF_POS)
                | WRPCR_PLLEN;
            // Write WRPCR and wait a short time (no explicit ready bit used here)
            dsi.wrpcr.write(|w| w.bits(wrpcr));
            // Clear prior interrupts (PLL lock/unlock, TE, EoR, regulator ready)
            dsi.wifcr.write(|w| {
                w.cplllif()
                    .set_bit()
                    .cplluif()
                    .set_bit()
                    .cteif()
                    .set_bit()
                    .cerif()
                    .set_bit()
                    .crrif()
                    .set_bit()
            });
            // Wait for PLL lock
            if !Self::wait_pll_lock(dsi, 500, 10_000) {
                Self::log_timeout("DSI: PLL lock timeout");
                return false;
            }

            // 2) Wrapper config: DPI + RGB565
            dsi.wcfgr
                .write(|w| w.bits(WCFGR_DSIM | WCFGR_COLMUX_RGB565));

            // 3) Enable wrapper and host; exit ULPS
            dsi.wcr.write(|w| w.bits(WCR_DSIEN));
            dsi.pctlr.write(|w| w.bits(PCTLR_CKE | PCTLR_DEN));
            // Wait for lanes to be active (clock + data lanes leave stop-state)
            if !Self::wait_lanes_ready(dsi, 500, 10_000) {
                Self::log_timeout("DSI: lanes ready timeout");
                return false;
            }

            // 4) Enable lanes in HS for video
            dsi.clcr.write(|w| w.bits(CLCR_DPCC | CLCR_DPCC_CLK));

            // 5) Video mode config: non-burst with sync pulses + enable
            dsi.vmcr.write(|w| w.bits(VMCR_VMT_NB_SYNC | VMCR_VMEN));
            // Optional: small delay after enabling video mode
            cortex_m::asm::delay(50_000);

            // 6) Small delay to let lanes settle
            cortex_m::asm::delay(100_000);
        }
        true
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    #[cfg(feature = "experimental_dsi_host")]
    fn wait_pll_lock(dsi: &DSIHOST, tries: u32, delay_cycles: u32) -> bool {
        let mut n = tries;
        while n > 0 {
            if dsi.wisr.read().pllls().bit() {
                return true;
            }
            cortex_m::asm::delay(delay_cycles);
            n -= 1;
        }
        false
    }

    #[cfg(feature = "experimental_dsi_host")]
    fn wait_lanes_ready(dsi: &DSIHOST, tries: u32, delay_cycles: u32) -> bool {
        let mut n = tries;
        while n > 0 {
            let psr = dsi.psr.read();
            let clk_active = !psr.pssc().bit();
            let d0_active = !psr.pss0().bit();
            // Assume 2 lanes; if single-lane, d1_active may remain true (stopped)
            let d1_active = !psr.pss1().bit();
            if clk_active && d0_active && d1_active {
                return true;
            }
            cortex_m::asm::delay(delay_cycles);
            n -= 1;
        }
        false
    }

    #[inline]
    #[cfg(feature = "experimental_dsi_host")]
    fn log_timeout(msg: &str) {
        #[cfg(feature = "semihosting")]
        {
            if let Ok(mut out) = hio::hstdout() {
                let _ = writeln!(out, "{}", msg);
            }
        }
        #[cfg(not(feature = "semihosting"))]
        {
            let _ = msg; // no-op
        }
    }

    /// Configure MPU region for SDRAM framebuffer as write-through, non-executable.
    fn configure_mpu_sdram_writethrough(base: u32, size_bytes: u32) {
        // Region size must be power-of-two and base must be aligned to size.
        // For H747I-DISCO SDRAM: base=0xD000_0000, size=32 MiB.
        // SAFETY: steals the core peripherals for the MPU only, during
        // single-threaded init when nothing else holds the MPU.
        unsafe {
            let p = cortex_m::Peripherals::steal();
            // Disable MPU
            p.MPU.ctrl.write(0);
            cortex_m::asm::dsb();
            cortex_m::asm::isb();

            // Compute RASR SIZE field: size = 2^(SIZE+1)
            let mut sz = 0u32;
            let mut n = size_bytes;
            while n > 1 {
                n >>= 1;
                sz += 1;
            }
            // SIZE encodes as (log2(size) - 1)
            sz = sz.saturating_sub(1);

            // Select region number 6 (arbitrary, avoid typical HAL regions)
            p.MPU.rnr.write(6);
            // Set base address
            p.MPU.rbar.write(base);
            // RASR attributes:
            // XN=1 (execute never), AP=0b011 (full access)
            // TEX=0, C=1, B=0, S=0 → Write-Through, No Write-Allocate, Non-Shareable
            // CRITICAL: S must be 0 — on Cortex-M7, Shareable Normal memory
            // bypasses the internal D-cache entirely, defeating Write-Through.
            // With S=0 + D-cache enabled, CPU writes go to BOTH cache and SDRAM
            // via the AXI write buffer, which batches transactions and prevents
            // CPU writes from monopolizing the bus (starving LTDC reads).
            // LTDC reads directly from SDRAM, which is always up-to-date
            // because Write-Through ensures every write reaches memory.
            let xn = 1u32 << 28;
            let ap = 0b011u32 << 24;
            let tex_cb_s = (0u32 << 19) | (1u32 << 17) | (0u32 << 16); // TEX=0,C=1,B=0
            let s = 0u32 << 18; // Non-Shareable (required for CM7 D-cache WT)
            let size_field = (sz & 0x1F) << 1;
            let enable = 1u32;
            p.MPU
                .rasr
                .write(xn | ap | s | tex_cb_s | size_field | enable);

            // Enable MPU with default memory map for privileged access
            // PRIVDEFENA=1 (bit 2), ENABLE=1 (bit 0)
            p.MPU.ctrl.write(0x5);
            cortex_m::asm::dsb();
            cortex_m::asm::isb();

            // Without D-cache, C=1 is ignored and writes go directly to AXI
            // (strongly-ordered behavior), monopolizing the bus.
            // SCB CCR register at 0xE000_ED14, D-cache enable = bit 16
            let ccr = (0xE000_ED14 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            if ccr & (1 << 16) == 0 {
                // Invalidate D-cache before enabling (ARM requirement)
                // DCISW approach: invalidate by set/way all cache sets
                // For simplicity, use CSSELR=0 (L1 D-cache) then loop sets×ways
                (0xE000_ED84 as *mut u32).write_volatile(0); // CSSELR = L1 data // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                cortex_m::asm::dsb();
                // CM7 L1 D-cache: 32 KB, 8-way, 128 sets, 32-byte lines
                for set in 0..128u32 {
                    for way in 0..8u32 {
                        let val = (way << 30) | (set << 5);
                        (0xE000_EF60 as *mut u32).write_volatile(val); // DCISW // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                    }
                }
                cortex_m::asm::dsb();
                cortex_m::asm::isb();
                // Enable D-cache (set bit 16 of CCR)
                (0xE000_ED14 as *mut u32).write_volatile(ccr | (1 << 16)); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                cortex_m::asm::dsb();
                cortex_m::asm::isb();
            }
        }
    }

    /// Return the address of the current back (off-screen) buffer.
    ///
    /// Deprecated u32 shim — prefer [`Self::back_phys`] for a typed
    /// [`PhysAddr`], or [`Self::with_back`] for a typed
    /// [`BackBuffer`] borrow scoped to a closure.
    #[deprecated(
        note = "use back_phys() for a typed PhysAddr or with_back() for a typed BackBuffer; this u32 shim is removed in Step 9 of the Register-Mashing Discipline migration"
    )]
    pub fn back_buffer_addr(&self) -> u32 {
        self.fb_addr_back
    }

    /// Return the address of the current front (displayed) buffer.
    ///
    /// Deprecated u32 shim — prefer [`Self::front_phys`] for a typed
    /// [`PhysAddr`], or [`Self::with_front`] for a typed
    /// [`FrontBuffer`] borrow scoped to a closure.
    #[deprecated(
        note = "use front_phys() for a typed PhysAddr or with_front() for a typed FrontBuffer; this u32 shim is removed in Step 9 of the Register-Mashing Discipline migration"
    )]
    pub fn front_buffer_addr(&self) -> u32 {
        self.fb_addr
    }

    /// Override the back-buffer address (for fixing double-buffer allocation).
    ///
    /// Deprecated u32 shim — prefer [`Self::set_back_phys`].
    #[deprecated(
        note = "use set_back_phys() for a typed PhysAddr; this u32 shim is removed in Step 9 of the Register-Mashing Discipline migration"
    )]
    pub fn set_back_buffer(&mut self, addr: u32) {
        self.fb_addr_back = addr;
    }

    // ── Typed framebuffer accessors (Step 5 of register-mashing migration) ──

    /// Typed physical address of the current front (displayed) buffer.
    ///
    /// Use this in preference to [`Self::front_buffer_addr`]; the
    /// [`PhysAddr`] newtype prevents accidentally mixing this address
    /// with a DMA bus address or an MMIO base.
    #[inline]
    pub fn front_phys(&self) -> PhysAddr {
        PhysAddr::new(self.fb_addr)
    }

    /// Typed physical address of the current back (off-screen) buffer.
    ///
    /// Use this in preference to [`Self::back_buffer_addr`]; the
    /// [`PhysAddr`] newtype prevents accidentally mixing this address
    /// with a DMA bus address or an MMIO base.
    #[inline]
    pub fn back_phys(&self) -> PhysAddr {
        PhysAddr::new(self.fb_addr_back)
    }

    /// Override the back-buffer address with a typed [`PhysAddr`].
    #[inline]
    pub fn set_back_phys(&mut self, addr: PhysAddr) {
        self.fb_addr_back = addr.raw();
    }

    /// Build a transient [`FrameBuffer`] over the current back buffer.
    ///
    /// # Safety
    ///
    /// The caller must ensure the SDRAM region `[fb_addr_back,
    /// fb_addr_back + stride * height)` is mapped, writable, and not
    /// concurrently accessed by LTDC scan-out (i.e. the back buffer is
    /// off-screen at call time). The returned [`FrameBuffer`] is owned
    /// by the caller for the duration of its scope; dropping it does not
    /// release the SDRAM region.
    ///
    /// Prefer [`Self::with_back`] which scopes the borrow to a closure.
    #[inline]
    pub unsafe fn build_back_framebuffer(&self) -> FrameBuffer {
        let stride = self.width as u32 * 4; // ARGB8888
        // SAFETY: caller contract.
        unsafe {
            FrameBuffer::from_phys(
                self.back_phys(),
                self.width as u32,
                self.height as u32,
                stride,
                PixelFmt::Argb8888,
            )
        }
    }

    /// Build a transient [`FrameBuffer`] over the current front buffer.
    ///
    /// # Safety
    ///
    /// The caller must ensure the SDRAM region is mapped and not
    /// concurrently written. CPU writes through this handle would tear
    /// against LTDC scan-out — the typed [`FrontBuffer`] returned by
    /// [`Self::with_front`] enforces this by exposing only `&` access.
    #[inline]
    pub unsafe fn build_front_framebuffer(&self) -> FrameBuffer {
        let stride = self.width as u32 * 4;
        // SAFETY: caller contract.
        unsafe {
            FrameBuffer::from_phys(
                self.front_phys(),
                self.width as u32,
                self.height as u32,
                stride,
                PixelFmt::Argb8888,
            )
        }
    }

    /// Invoke `f` with a typed [`BackBuffer`] borrow over the current
    /// back buffer.
    ///
    /// The borrow is scoped to the closure call so it cannot escape and
    /// alias outside the `with_back` lifetime. While the closure runs,
    /// callers may pass the borrow to typed DMA2D submission methods
    /// ([`crate::dma2d::Dma2dBlitter::start_fill_typed`]) and to typed
    /// overlay methods
    /// ([`crate::dma2d_draw::Dma2dOverlayCtx::fill_rect_rotated_typed`])
    /// — the borrow checker enforces that an outstanding `InFlight<_,
    /// BackBuffer<_>>` cannot coexist with CPU access.
    ///
    /// # Safety
    ///
    /// Construction of the underlying [`FrameBuffer`] is `unsafe`
    /// because it asserts the SDRAM region is mapped and unaliased; this
    /// method delegates that contract to the caller. Convenience-wise,
    /// `with_back` is the typed equivalent of taking the back-buffer
    /// address and using it directly — it does not add validation, only
    /// borrow discipline.
    #[inline]
    pub unsafe fn with_back<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut BackBuffer<'_>) -> R,
    {
        // SAFETY: delegated to caller via the `unsafe fn` declaration.
        let mut fb = unsafe { self.build_back_framebuffer() };
        let mut bb = BackBuffer::wrap(&mut fb);
        f(&mut bb)
    }

    /// Invoke `f` with a typed [`FrontBuffer`] borrow over the current
    /// front buffer. The closure receives `&` access only — see
    /// [`FrontBuffer`] for the rationale.
    ///
    /// # Safety
    ///
    /// See [`Self::with_back`].
    #[inline]
    pub unsafe fn with_front<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&FrontBuffer<'_>) -> R,
    {
        // SAFETY: delegated to caller via the `unsafe fn` declaration.
        let fb = unsafe { self.build_front_framebuffer() };
        let fbuf = FrontBuffer::wrap(&fb);
        f(&fbuf)
    }

    /// Return the display dimensions as (width, height) in pixels.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    /// Temporarily take the DMA2D peripheral for external use.
    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    pub fn take_dma2d_raw(&mut self) -> Option<stm32h7::stm32h747cm7::DMA2D> {
        self.dma2d.take()
    }

    /// Return the DMA2D peripheral after external use.
    #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
    pub fn return_dma2d_raw(&mut self, dma2d: stm32h7::stm32h747cm7::DMA2D) {
        self.dma2d = Some(dma2d);
    }

    /// Publish the back buffer's address into `ready` (for a DSI ERIF
    /// ISR to consume and update L1CFBAR), then block until the ISR
    /// has signalled consumption by clearing `ready` to 0. Once the
    /// ISR has consumed the publish, LTDC is scanning the new front
    /// and the old front is free to become the new back; this method
    /// `mem::swap`s the internal `fb_addr` / `fb_addr_back` pair to
    /// reflect that ownership transfer.
    ///
    /// 2026-05-17 (disco-analyzer wave-3 round-15): replaces the
    /// MMIO-from-main-thread `swap()` pattern with a single-writer
    /// ISR model (mirrors `examples/stm32h747i-disco/freertos_entry.rs`
    /// where ERIF ISR + present_task own all LTDC writes). Eliminates
    /// the render-vs-LTDC race that produced beat-frequency flicker.
    pub fn publish_back_and_wait(&mut self, ready: &core::sync::atomic::AtomicU32) {
        let new_front = self.fb_addr_back;
        cortex_m::asm::dsb(); // ensure back-buffer writes are visible to LTDC before publish
        ready.store(new_front, core::sync::atomic::Ordering::Release);
        // Block until the DSI ERIF ISR has consumed the publish. The
        // ISR writes 0 back into `ready` after writing L1CFBAR +
        // SRCR.IMR, so a load of 0 here means LTDC is now scanning the
        // new front. Old front is safe to render into next.
        while ready.load(core::sync::atomic::Ordering::Acquire) != 0 {
            core::hint::spin_loop();
        }
        core::mem::swap(&mut self.fb_addr, &mut self.fb_addr_back);
    }

    /// (Deprecated for the ERIF-driven pattern; see
    /// `publish_back_and_wait`.) Atomically swap the LTDC layer-1
    /// framebuffer pointer to the back buffer and trigger a shadow
    /// reload. Used at boot for the first frame before the ERIF ISR
    /// is armed; once ERIE is enabled callers should use
    /// `publish_back_and_wait` instead.
    pub fn swap(&mut self) {
        // 2026-05-17 (wave-3 round-14): critical section around the
        // L1CFBAR + SRCR.IMR pair. Without it the bare-metal SysTick
        // ISR (which pulses DSI_WCR.LTDCEN at 60 Hz) can fire between
        // those two writes, see the new L1CFBAR but un-reloaded
        // shadow, and trigger a scan with stale shadow state. The
        // visible symptom is intermittent flashing at the beat
        // frequency of (panel scan rate / render rate). Disabling
        // interrupts across the pair makes the swap atomic w.r.t. the
        // ISR — any pending SysTick fires AFTER both writes land.
        cortex_m::interrupt::free(|_| {
            cortex_m::asm::dsb();
            let next = self.fb_addr_back;
            // SAFETY: writes the LTDC layer frame-buffer address; `self` owns the LTDC
            // and `next` is a frame buffer this driver allocated.
            unsafe {
                (0x5000_10AC as *mut u32).write_volatile(next); // L1CFBAR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                (0x5000_1024 as *mut u32).write_volatile(1); // SRCR.IMR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            }
            core::mem::swap(&mut self.fb_addr, &mut self.fb_addr_back);
            cortex_m::asm::dsb();
        });
    }

    /// Swap LTDC layer address between front/back buffers and reload.
    ///
    /// Clears ERIF before triggering LTDCEN so the next `wait_frame_done()`
    /// detects THIS frame's scan completion rather than a stale flag.
    pub fn present(&mut self) {
        // Ensure all Write-Through cache writes have drained to SDRAM
        // before LTDC starts reading the new buffer.
        cortex_m::asm::dsb();
        let next = self.fb_addr_back;
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe {
            // 1. Clear stale ERIF so the DSI ISR doesn't fire on the
            //    previous scan's flag before we finish the swap.
            (0x5000_0410u32 as *mut u32).write_volatile(0x02); // WIFCR.CERIF // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            cortex_m::asm::dsb();

            // 2. Swap layer address and trigger shadow reload.
            (0x5000_10AC as *mut u32).write_volatile(next); // L1CFBAR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (0x5000_1024 as *mut u32).write_volatile(1); // SRCR.IMR // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
        core::mem::swap(&mut self.fb_addr, &mut self.fb_addr_back);
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe {
            // 3. Enable LTDCEN — next TE edge triggers LTDC to scan.
            (0x5000_0404 as *mut u32).write_volatile(0x0C); // DSI_WCR: DSIEN+LTDCEN // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            // 4. Clear any spurious ERIF from the LTDCEN re-enable.
            cortex_m::asm::dsb();
            (0x5000_0410u32 as *mut u32).write_volatile(0x02); // WIFCR.CERIF // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }
        // The real ERIF fires ~14ms later when the scan completes.
    }

    /// Block until LTDC finishes scanning the current front buffer.
    ///
    /// ERIF was cleared by the preceding `present()`. This polls until
    /// ERIF fires, indicating the scan is done and the AXI bus is free.
    /// Measured scan time: ~14.3ms (5.7M cycles at 400MHz).
    /// At 30fps (33ms frame budget), this leaves ~19ms safe write window.
    ///
    /// Returns DWT cycles waited. 0 means scan was already done.
    /// `u32::MAX` means timeout (LTDC stuck).
    pub fn wait_frame_done(&self) -> u32 {
        const WISR: *const u32 = 0x5000_040C as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const WIFCR: *mut u32 = 0x5000_0410 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const DWT_CYCCNT: *const u32 = 0xE000_1004 as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: volatile reads of the DWT cycle counter (read-only).
        unsafe {
            let t0 = DWT_CYCCNT.read_volatile();
            // Poll until ERIF fires (cleared by present()).
            // Budget 20ms (8M iterations) for timeout.
            let mut timeout = 8_000_000u32;
            while timeout > 0 {
                if WISR.read_volatile() & 0x02 != 0 {
                    WIFCR.write_volatile(0x02); // clear for next cycle
                    let t1 = DWT_CYCCNT.read_volatile();
                    return t1.wrapping_sub(t0);
                }
                timeout -= 1;
            }
        }
        u32::MAX
    }

    /// Check if LTDC FIFO underrun has occurred (diagnostic).
    /// Returns `true` if underrun flag is set, and clears it.
    pub fn check_fifo_underrun(&self) -> bool {
        const LTDC_ISR: *const u32 = 0x5000_1038 as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const LTDC_ICR: *mut u32 = 0x5000_103C as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: volatile access to LTDC/DSI registers at their fixed RM0399
        // addresses; the display driver owns both peripherals here.
        unsafe {
            let isr = LTDC_ISR.read_volatile();
            if isr & 0x02 != 0 {
                // FUIF
                LTDC_ICR.write_volatile(0x02); // CFUIF
                return true;
            }
        }
        false
    }

    /// Non-blocking check: has LTDC finished scanning the front buffer?
    /// Returns true if DSI_WISR.ERIF is set (we're in the back porch).
    /// Does NOT clear the flag — present() handles that.
    #[inline]
    pub fn check_erif(&self) -> bool {
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        unsafe { (0x5000_040Cu32 as *const u32).read_volatile() & 0x02 != 0 } // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
    }

    /// Returns true when LTDC is NOT actively reading from SDRAM.
    ///
    /// Reads LTDC_CDSR.VDES (bit 0): 1 = vertical data enable active
    /// (LTDC is generating display data from memory).  When VDES is 0,
    /// the SDRAM bus is free for DMA2D / CPU.
    #[inline]
    pub fn ltdc_bus_idle(&self) -> bool {
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        unsafe { (0x5000_1048u32 as *const u32).read_volatile() & 0x01 == 0 } // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
    }

    /// Read DSI/LTDC diagnostic registers.
    /// Returns `(wisr, ltdc_isr, cpsr, cdsr)`:
    /// - wisr: DSI_WISR — ERIF (bit 1), TEIF (bit 0)
    /// - ltdc_isr: LTDC_ISR — FUIF (bit 1), LIF (bit 0)
    /// - cpsr: LTDC_CPSR — current scan position
    /// - cdsr: LTDC_CDSR — VSYNC/HSYNC/data-enable phase state
    pub fn diagnose_dsi_state(&self) -> (u32, u32, u32, u32) {
        // SAFETY: volatile read of a DSI/LTDC register at its fixed RM0399 address
        // (always mapped); reading has no side effects on memory.
        unsafe {
            let wisr = (0x5000_040Cu32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let ltdc_isr = (0x5000_1038u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cpsr = (0x5000_1044u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let cdsr = (0x5000_1048u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            (wisr, ltdc_isr, cpsr, cdsr)
        }
    }

    #[cfg(all(
        feature = "stm32h747i_disco",
        any(target_arch = "arm", target_arch = "aarch64")
    ))]
    /// Initialize SDRAM from scratch at the post-HAL clock rate.
    ///
    /// Configures FMC GPIO pins (AF12), enables FMC clock, then performs
    /// a full JEDEC init sequence. Can be called with or without the
    /// early PAC init (pac_sdram_init feature).
    ///
    /// IS42S32800J-6: 4 banks × 4096 rows × 512 cols × 32 bits, 166 MHz max.
    /// SDCLK = hclk3/2 = 100 MHz (10 ns/cycle).
    fn init_sdram() -> u32 {
        // ── FMC GPIO pin setup (AF12, high-speed, push-pull) ────────────
        // STM32H747I-DISCO SDRAM pin mapping (IS42S32800J):
        //   GPIOD: 0,1,8,9,10,14,15
        //   GPIOE: 0,1,7,8,9,10,11,12,13,14,15
        //   GPIOF: 0,1,2,3,4,5,11,12,13,14,15
        //   GPIOG: 0,1,2,4,5,8,15
        //   GPIOH: 5,6,7,8,9,10,11,12,13,14,15
        //   GPIOI: 0,1,2,3,4,5,6,7,9,10
        // SAFETY: FMC/GPIO/RCC configuration at fixed RM0399 addresses during
        // single-threaded init, before SDRAM holds any Rust data.
        unsafe {
            // Enable GPIO D-I clocks (AHB4ENR bits 3-8)
            let ahb4enr = 0x5802_44E0u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ahb4enr.write_volatile(
                ahb4enr.read_volatile()
                    | (1 << 3)
                    | (1 << 4)
                    | (1 << 5)
                    | (1 << 6)
                    | (1 << 7)
                    | (1 << 8),
            );
            let _ = (ahb4enr as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)

            // Enable FMC clock (AHB3ENR bit 12)
            let ahb3enr = (0x5802_4400 + 0xD4) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            ahb3enr.write_volatile(ahb3enr.read_volatile() | (1 << 12));
            let _ = (ahb3enr as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        }

        // Configure pin as AF12, very-high speed, push-pull
        #[inline(always)]
        fn fmc_pin(gpio_base: u32, pin: u32) {
            // SAFETY: FMC/GPIO/RCC configuration at fixed RM0399 addresses during
            // single-threaded init, before SDRAM holds any Rust data.
            unsafe {
                let moder = gpio_base as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                let ospeedr = (gpio_base + 0x08) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                let afr = if pin < 8 {
                    (gpio_base + 0x20) as *mut u32 // AFRL // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                } else {
                    (gpio_base + 0x24) as *mut u32 // AFRH // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
                };
                let bit = if pin < 8 { pin } else { pin - 8 };
                // MODER: AF mode (0b10)
                let m = moder.read_volatile();
                moder.write_volatile((m & !(3 << (pin * 2))) | (2 << (pin * 2)));
                // OSPEEDR: very high (0b11)
                let s = ospeedr.read_volatile();
                ospeedr.write_volatile((s & !(3 << (pin * 2))) | (3 << (pin * 2)));
                // AFR: AF12 (0xC)
                let a = afr.read_volatile();
                afr.write_volatile((a & !(0xF << (bit * 4))) | (0xC << (bit * 4)));
            }
        }

        const GPIOD: u32 = 0x5802_0C00;
        const GPIOE: u32 = 0x5802_1000;
        const GPIOF: u32 = 0x5802_1400;
        const GPIOG: u32 = 0x5802_1800;
        const GPIOH: u32 = 0x5802_1C00;
        const GPIOI: u32 = 0x5802_2000;

        for &p in &[0, 1, 8, 9, 10, 14, 15] {
            fmc_pin(GPIOD, p);
        }
        for &p in &[0, 1, 7, 8, 9, 10, 11, 12, 13, 14, 15] {
            fmc_pin(GPIOE, p);
        }
        for &p in &[0, 1, 2, 3, 4, 5, 11, 12, 13, 14, 15] {
            fmc_pin(GPIOF, p);
        }
        for &p in &[0, 1, 2, 4, 5, 8, 15] {
            fmc_pin(GPIOG, p);
        }
        for &p in &[5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] {
            fmc_pin(GPIOH, p);
        }
        for &p in &[0, 1, 2, 3, 4, 5, 6, 7, 9, 10] {
            fmc_pin(GPIOI, p);
        }

        // GPIO telemetry: verify clocks and pin config
        const D3_GPIO: *mut u32 = 0x3800_0500u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            let ahb4enr = (0x5802_44E0u32 as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let gpiod_moder = (GPIOD as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let gpiod_afrh = ((GPIOD + 0x24) as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let gpiof_moder = (GPIOF as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            D3_GPIO.write_volatile(0x6F10_0001); // sentinel
            D3_GPIO.add(1).write_volatile(ahb4enr);
            D3_GPIO.add(2).write_volatile(gpiod_moder);
            D3_GPIO.add(3).write_volatile(gpiod_afrh);
            D3_GPIO.add(4).write_volatile(gpiof_moder);
        }

        // ── FMC SDRAM controller init ───────────────────────────────────
        // STM32H747I-DISCO: SDRAM on FMC Bank 2 (SDNE1=PH6, SDCKE1=PH7)
        const FMC_BCR1: *mut u32 = 0x5200_4000u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDCR1: *mut u32 = 0x5200_4140u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDCR2: *mut u32 = 0x5200_4144u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDTR1: *mut u32 = 0x5200_4148u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDTR2: *mut u32 = 0x5200_414Cu32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDCMR: *mut u32 = 0x5200_4150u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDRTR: *mut u32 = 0x5200_4154u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        const FMC_SDSR: *const u32 = 0x5200_4158u32 as *const u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)

        #[inline(always)]
        fn sdram_busy_wait() {
            // SAFETY: volatile read of FMC SDSR at its fixed address.
            while unsafe { FMC_SDSR.read_volatile() } & (1 << 5) != 0 {
                cortex_m::asm::nop();
            }
        }
        fn sdram_cmd(mode: u32, nrfs: u32, mrd: u32) {
            sdram_busy_wait();
            // SAFETY: FMC/GPIO/RCC configuration at fixed RM0399 addresses during
            // single-threaded init, before SDRAM holds any Rust data.
            unsafe {
                FMC_SDCMR.write_volatile(
                    ((mrd & 0x1FFF) << 9)
                    | ((nrfs & 0xF) << 5)
                    | (1 << 3)          // CTB2 = bank 2 (SDNE1/SDCKE1 on H747I-DISCO)
                    | (mode & 0x7),
                );
            }
            sdram_busy_wait();
        }

        // D3 SRAM telemetry base for SDRAM reinit
        const D3: *mut u32 = 0x3800_0400u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.write_volatile(0x5D_000001); // entered reinit

            // FMC peripheral reset + full JEDEC reinit at post-HAL clock.
            // The early PAC init (SDCLK=0b10) runs at 32 MHz. After HAL
            // changes hclk3 to 200 MHz, SDCLK becomes 100 MHz with wrong
            // timing params. Reset the FMC and reinitialize from scratch.

            let old_sdcr1 = FMC_SDCR1.read_volatile();
            let old_sdsr = FMC_SDSR.read_volatile();
            D3.add(1).write_volatile(old_sdcr1); // old SDCR1
            D3.add(4).write_volatile(old_sdsr); // old SDSR

            // Step 1: FMC peripheral reset via RCC_AHB3RSTR bit 12
            const RCC_AHB3RSTR: *mut u32 = (0x5802_4400 + 0x7C) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let rstr = RCC_AHB3RSTR.read_volatile();
            RCC_AHB3RSTR.write_volatile(rstr | (1 << 12)); // assert
            cortex_m::asm::dsb();
            cortex_m::asm::delay(10_000);
            RCC_AHB3RSTR.write_volatile(rstr & !(1 << 12)); // release
            cortex_m::asm::dsb();
            cortex_m::asm::delay(10_000);

            // Re-enable FMC clock + FMCEN after reset
            const RCC_AHB3ENR: *mut u32 = (0x5802_4400 + 0xD4) as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            RCC_AHB3ENR.write_volatile(RCC_AHB3ENR.read_volatile() | (1 << 12));
            let _ = (RCC_AHB3ENR as *const u32).read_volatile(); // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            FMC_BCR1.write_volatile(FMC_BCR1.read_volatile() | (1u32 << 31));
            cortex_m::asm::dsb();
            cortex_m::asm::delay(10_000);

            // Verify reset cleared SDCR1
            let post_reset_sdcr1 = FMC_SDCR1.read_volatile();
            D3.add(10).write_volatile(post_reset_sdcr1); // should be 0x02D0

            // Step 2: Configure SDRAM Bank 2 registers.
            // SDCR1: shared bits only (SDCLK, RBURST, RPIPE). Bank-specific
            // bits (NC, NR, MWID, NB, CAS, WP) go in SDCR2.
            FMC_SDCR1.write_volatile(
                (0b00 << 13)  // RPIPE  = 0 (shared, only in SDCR1)
                | (1 << 12)   // RBURST = 1 (shared, only in SDCR1)
                | (0b10 << 10), // SDCLK  = hclk3/2 (shared, only in SDCR1)
            );
            // SDCR2: bank-specific config for IS42S32800J
            FMC_SDCR2.write_volatile(
                (0 << 9)      // WP     = 0
                | (0b11 << 7) // CAS    = 3
                | (1 << 6)    // NB     = 4 banks
                | (0b10 << 4) // MWID   = 32-bit
                | (0b01 << 2) // NR     = 12-bit row
                | (0b01 << 0), // NC     = 9-bit column
            );

            // SDTR1: shared timing (TRP, TRC must be in SDTR1 per RM0399)
            FMC_SDTR1.write_volatile(
                (1 << 20) // TRP  = 1 → 2 cycles (20 ns ≥ 18 ns) — shared
                | (5 << 12), // TRC  = 5 → 6 cycles (60 ns ≥ 60 ns) — shared
            );
            // SDTR2: bank-specific timing for IS42S32800J-6 at 100 MHz
            FMC_SDTR2.write_volatile(
                (1 << 24)   // TRCD = 1 → 2 cycles (20 ns ≥ 18 ns)
                | (1 << 16) // TWR  = 1 → 2 cycles
                | (4 << 8)  // TRAS = 4 → 5 cycles (50 ns ≥ 42 ns)
                | (7 << 4)  // TXSR = 7 → 8 cycles (80 ns ≥ 72 ns)
                | (1 << 0), // TMRD = 1 → 2 cycles
            );
            cortex_m::asm::dsb();

            // Step 3: Re-enable FMC
            FMC_BCR1.write_volatile(FMC_BCR1.read_volatile() | (1u32 << 31));
            cortex_m::asm::dsb();
            cortex_m::asm::delay(10_000);
        }

        // Step 4: Full JEDEC cold init at the new clock rate (RM0399 §23.9.3).
        // Capture SDSR after each command to verify execution.
        sdram_cmd(0b001, 0, 0); // clock config enable
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(11).write_volatile(FMC_SDSR.read_volatile());
        } // SDSR after clk_en
        cortex_m::asm::delay(1_000_000); // generous 2.5 ms (≥ 100 µs required)
        sdram_cmd(0b010, 0, 0); // precharge all
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(12).write_volatile(FMC_SDSR.read_volatile());
        } // SDSR after precharge
        sdram_cmd(0b011, 7, 0); // 8× auto-refresh
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(13).write_volatile(FMC_SDSR.read_volatile());
        } // SDSR after refresh
        sdram_cmd(0b100, 0, 0x0230); // load mode register (BL=1, CAS=3, sequential)
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(14).write_volatile(FMC_SDSR.read_volatile());
        } // SDSR after LMR
        sdram_cmd(0b000, 0, 0); // normal mode
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(15).write_volatile(FMC_SDSR.read_volatile());
        } // SDSR after normal

        // Refresh: 64 ms / 4096 rows at 100 MHz → 1562; use 683 (conservative)
        // SAFETY: FMC/GPIO/RCC configuration at fixed RM0399 addresses during
        // single-threaded init, before SDRAM holds any Rust data.
        unsafe {
            FMC_SDRTR.write_volatile(683 << 1);
        }
        sdram_busy_wait();

        // Also capture SDCMR readback, BCR1, SDTR1 for full picture
        // SAFETY: telemetry breadcrumbs. Register reads are volatile reads of fixed
        // addresses; breadcrumb words live in D3 SRAM4 or the D1_CM4 AXI SRAM share,
        // outside every CM7 allocation (CM7 data, heap and stack are in DTCM). The
        // words are reserved by convention, not by the linker, and both regions are
        // CM4-owned in memory.x (see the managed-memory proposal).
        unsafe {
            D3.add(16).write_volatile(FMC_SDCMR.read_volatile()); // SDCMR (should be 0)
            D3.add(17).write_volatile(FMC_BCR1.read_volatile()); // BCR1
            D3.add(18).write_volatile(FMC_SDTR1.read_volatile()); // SDTR1
        }

        // Diagnostics: readback registers + multi-address RAM test
        // SAFETY: FMC readback plus a write/read test of SDRAM words before any
        // allocation exists, so no Rust object lives there yet; breadcrumbs as
        // described for the init telemetry above.
        unsafe {
            let new_sdcr1 = FMC_SDCR1.read_volatile();
            let new_sdsr = FMC_SDSR.read_volatile();
            D3.add(2).write_volatile(new_sdcr1); // new SDCR1
            D3.add(5).write_volatile(new_sdsr); // new SDSR

            // Write 4 distinct values to 4 widely-spaced addresses
            let p0 = 0xD000_0000u32 as *mut u32; // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let p1 = 0xD000_1000u32 as *mut u32; // +4 KiB // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let p2 = 0xD010_0000u32 as *mut u32; // +1 MiB // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            let p3 = 0xD100_0000u32 as *mut u32; // +16 MiB // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
            p0.write_volatile(0xCAFE_0000);
            p1.write_volatile(0xCAFE_1111);
            p2.write_volatile(0xCAFE_2222);
            p3.write_volatile(0xCAFE_3333);
            cortex_m::asm::dsb();
            // Read all four back
            let r0 = p0.read_volatile();
            let r1 = p1.read_volatile();
            let r2 = p2.read_volatile();
            let r3 = p3.read_volatile();
            D3.add(6).write_volatile(r0); // expect 0xCAFE_0000
            D3.add(7).write_volatile(r1); // expect 0xCAFE_1111
            D3.add(8).write_volatile(r2); // expect 0xCAFE_2222
            D3.add(9).write_volatile(r3); // expect 0xCAFE_3333
            D3.write_volatile(0x5D_000002); // reinit complete
        }

        0xD000_0000
    }

    #[inline(always)]
    #[allow(dead_code)]
    fn rgb565(r: u8, g: u8, b: u8) -> u16 {
        let r5 = (r as u16) >> 3;
        let g6 = (g as u16) >> 2;
        let b5 = (b as u16) >> 3;
        (r5 << 11) | (g6 << 5) | b5
    }

    /// Fill the framebuffer with a SMPTE color bars pattern.
    #[allow(dead_code)]
    fn fill_smpte_bars_rgb565(fb: *mut u16, width: u16, height: u16) {
        let w = width as usize;
        let h = height as usize;
        let top_h = (h * 2) / 3; // Top 2/3: standard bars
        let mid_h = top_h + (h / 6); // Next 1/6: alt bars
        let bot_h = h; // Bottom 1/6: pluge/simple

        // Top bars: White, Yellow, Cyan, Green, Magenta, Red, Blue
        let top_colors = [
            Self::rgb565(191, 191, 191), // 75% white
            Self::rgb565(191, 191, 0),   // 75% yellow
            Self::rgb565(0, 191, 191),   // 75% cyan
            Self::rgb565(0, 191, 0),     // 75% green
            Self::rgb565(191, 0, 191),   // 75% magenta
            Self::rgb565(191, 0, 0),     // 75% red
            Self::rgb565(0, 0, 191),     // 75% blue
        ];
        let seg_w = w / top_colors.len();
        for y in 0..top_h {
            let row = y * w;
            for i in 0..top_colors.len() {
                let x0 = i * seg_w;
                let x1 = if i + 1 == top_colors.len() {
                    w
                } else {
                    (i + 1) * seg_w
                };
                for x in x0..x1 {
                    // SAFETY: `fb` is the caller's `width` x `height` framebuffer; `x < width`
                    // and `row` indexes a line below `height`, so the write is in bounds.
                    unsafe {
                        fb.add(row + x).write_volatile(top_colors[i]);
                    }
                }
            }
        }

        // Middle bars: Blue, Black, Magenta, Black, Cyan, Black, Gray
        let mid_colors = [
            Self::rgb565(0, 0, 191),   // blue
            Self::rgb565(0, 0, 0),     // black
            Self::rgb565(191, 0, 191), // magenta
            Self::rgb565(0, 0, 0),     // black
            Self::rgb565(0, 191, 191), // cyan
            Self::rgb565(0, 0, 0),     // black
            Self::rgb565(96, 96, 96),  // gray (50%)
        ];
        let seg_w2 = w / mid_colors.len();
        for y in top_h..mid_h {
            let row = y * w;
            for i in 0..mid_colors.len() {
                let x0 = i * seg_w2;
                let x1 = if i + 1 == mid_colors.len() {
                    w
                } else {
                    (i + 1) * seg_w2
                };
                for x in x0..x1 {
                    // SAFETY: `fb` is the caller's `width` x `height` framebuffer; `x < width`
                    // and `row` indexes a line below `height`, so the write is in bounds.
                    unsafe {
                        fb.add(row + x).write_volatile(mid_colors[i]);
                    }
                }
            }
        }

        // Bottom: simple PLUGE approximation (dark, near-black, black, white)
        let bot_colors = [
            Self::rgb565(0, 0, 0),
            Self::rgb565(8, 8, 8),
            Self::rgb565(0, 0, 0),
            Self::rgb565(255, 255, 255),
        ];
        let seg_w3 = w / bot_colors.len();
        for y in mid_h..bot_h {
            let row = y * w;
            for i in 0..bot_colors.len() {
                let x0 = i * seg_w3;
                let x1 = if i + 1 == bot_colors.len() {
                    w
                } else {
                    (i + 1) * seg_w3
                };
                for x in x0..x1 {
                    // SAFETY: `fb` is the caller's `width` x `height` framebuffer; `x < width`
                    // and `row` indexes a line below `height`, so the write is in bounds.
                    unsafe {
                        fb.add(row + x).write_volatile(bot_colors[i]);
                    }
                }
            }
        }
    }

    /// Fill a framebuffer with SMPTE color bars in ARGB8888 format.
    #[allow(dead_code)]
    fn fill_smpte_bars_argb8888(fb: *mut u32, width: u16, height: u16) {
        let w = width as usize;
        let h = height as usize;
        let top_h = (h * 2) / 3;
        let mid_h = top_h + (h / 6);

        let argb = |r: u8, g: u8, b: u8| -> u32 {
            0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
        };

        // Top 2/3: 75% white, yellow, cyan, green, magenta, red, blue
        let top = [
            argb(191, 191, 191),
            argb(191, 191, 0),
            argb(0, 191, 191),
            argb(0, 191, 0),
            argb(191, 0, 191),
            argb(191, 0, 0),
            argb(0, 0, 191),
        ];
        // Middle 1/6: blue, black, magenta, black, cyan, black, gray
        let mid = [
            argb(0, 0, 191),
            argb(0, 0, 0),
            argb(191, 0, 191),
            argb(0, 0, 0),
            argb(0, 191, 191),
            argb(0, 0, 0),
            argb(96, 96, 96),
        ];
        // Bottom 1/6: dark, near-black, black, white
        let bot = [
            argb(8, 8, 8),
            argb(2, 2, 2),
            argb(0, 0, 0),
            argb(255, 255, 255),
        ];

        let fill_rows = |colors: &[u32], y0: usize, y1: usize| {
            let seg = w / colors.len();
            for y in y0..y1 {
                let row = y * w;
                for (i, &c) in colors.iter().enumerate() {
                    let x0 = i * seg;
                    let x1 = if i + 1 == colors.len() {
                        w
                    } else {
                        (i + 1) * seg
                    };
                    for x in x0..x1 {
                        // SAFETY: `fb` is the caller's `width` x `height` framebuffer; `x < width`
                        // and `row` indexes a line below `height`, so the write is in bounds.
                        unsafe {
                            fb.add(row + x).write_volatile(c);
                        }
                    }
                }
            }
        };
        fill_rows(&top, 0, top_h);
        fill_rows(&mid, top_h, mid_h);
        fill_rows(&bot, mid_h, h);
    }
}

impl<B: Blitter> DisplayDriver for Stm32h747iDiscoDisplay<B> {
    fn screen(&self) -> crate::screen::Screen {
        // Step 2: expose the current dimensions via the Screen trait
        // without changing behaviour. The hardcoded 480x800 physical
        // framebuffer is reported as logical Deg0; Task 3 step 5 will
        // switch this to Deg90 with logical (800, 480) once flush() and
        // the compositor are Screen-aware.
        crate::screen::Screen::landscape(self.width as u32, self.height as u32)
    }
    fn flush(&mut self, area: Rect, colors: &[Color]) {
        // Clip to screen bounds
        let sw = self.width as i32;
        let sh = self.height as i32;
        let x0 = core::cmp::max(0, area.x);
        let y0 = core::cmp::max(0, area.y);
        let x1 = core::cmp::min(sw, area.x + area.width);
        let y1 = core::cmp::min(sh, area.y + area.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let w = (x1 - x0) as usize;
        let h = (y1 - y0) as usize;
        let src_stride = area.width as usize;
        // Draw into back buffer when available to reduce tearing
        let dst_base = if self.fb_addr_back != 0 && self.fb_addr_back != self.fb_addr {
            self.fb_addr_back
        } else {
            self.fb_addr
        } as usize;

        // Prefer DMA2D path when available by staging the ARGB8888 source
        // into SDRAM (write-through MPU region) so no cache maintenance is
        // required for DMA reads. Fallback to CPU if allocation fails or DMA2D
        // feature is disabled.
        #[cfg(all(feature = "dma2d", any(target_arch = "arm", target_arch = "aarch64")))]
        if let Some(dma2d) = self.dma2d.take() {
            // Acquire a staging buffer from the pool (ARGB8888)
            let stage_bytes = w * h * 4;
            if let Some((pool_ix, stage_ptr)) = self.staging_get(stage_bytes) {
                // Pack the clipped area into staging (row-major, tight stride)
                // SAFETY: `stage_ptr` is the staging buffer `staging_get` returned for
                // `w * h * 4` bytes; the loop writes exactly `w * h` pixels.
                unsafe {
                    let mut dst = stage_ptr;
                    for row in 0..h {
                        let src_off = row * src_stride;
                        for col in 0..w {
                            let Color(r, g, b, a) = colors[src_off + col];
                            // ARGB8888 order for DMA2D
                            core::ptr::write(dst, a);
                            dst = dst.add(1);
                            core::ptr::write(dst, r);
                            dst = dst.add(1);
                            core::ptr::write(dst, g);
                            dst = dst.add(1);
                            core::ptr::write(dst, b);
                            dst = dst.add(1);
                        }
                    }
                }
                let dst_stride_bytes = (self.width as usize) * 2;
                let dst_start = dst_base + ((y0 as usize) * dst_stride_bytes) + ((x0 as usize) * 2);
                let dst_offset = dst_stride_bytes - (w * 2);
                // SAFETY: raw DMA2D register writes through the driver-owned blitter;
                // source is the staging buffer above and destination the clipped area of
                // this driver's frame buffer; the transfer completes before return.
                unsafe {
                    // Configure DMA2D: M2M_PFC ARGB8888 -> RGB565
                    dma2d.fgmar.write(|w| w.bits(stage_ptr as u32));
                    dma2d.fgor.write(|w| w.bits(0));
                    dma2d.fgpfccr.write(|w| w.bits(0)); // ARGB8888
                    dma2d.omar.write(|w| w.bits(dst_start as u32));
                    dma2d.oor.write(|w| w.bits(dst_offset as u32));
                    dma2d.opfccr.write(|w| w.bits(2)); // RGB565
                    dma2d
                        .nlr
                        .write(|wr| wr.bits(((h as u32) << 16) | (w as u32)));
                    dma2d.cr.write(|w| w.bits(0x0001_0000)); // M2M_PFC
                    dma2d.cr.modify(|r, w| w.bits(r.bits() | 1)); // START
                    while dma2d.isr.read().bits() & 1 == 0 {}
                    dma2d.ifcr.write(|w| w.bits(1));
                }
                self.dma2d = Some(dma2d);
                self.staging_release(pool_ix);
                return;
            } else {
                // Put back DMA2D and fall through to CPU path
                self.dma2d = Some(dma2d);
            }
        }

        // CPU fallback path
        {
            let dst_ptr = dst_base as *mut u16;
            for row in 0..h {
                let src_off = row * src_stride;
                let dst_off = ((y0 as usize + row) * self.width as usize) + x0 as usize;
                for col in 0..w {
                    let Color(r, g, b, a) = colors[src_off + col];
                    let r5 = (r as u16) >> 3;
                    let g6 = (g as u16) >> 2;
                    let b5 = (b as u16) >> 3;
                    let rgb565: u16 = (r5 << 11) | (g6 << 5) | b5;
                    // SAFETY: `dst_off + col` addresses a pixel of the clipped `w` x `h` area
                    // inside this driver's `width` x `height` frame buffer.
                    unsafe {
                        dst_ptr.add(dst_off + col).write_volatile(rgb565);
                    }
                    let _ = a;
                }
            }
        }
        // Layer uses direct framebuffer; no register reload required for content updates.
    }
}

/// Touch input driver for the STM32H747I-DISCO board.
///
/// Polls the FT5336 capacitive controller over I²C and optionally uses an
/// interrupt line. When no interrupt is provided the driver simply polls the
/// controller each time [`poll`](InputDevice::poll) is called.
#[cfg(feature = "stm32h747i_disco")]
pub struct Stm32h747iDiscoInput<I2C, INT> {
    touch: Ft5336<I2C>,
    int: INT,
    last: Option<(u16, u16)>,
    last_count: u8,
    /// Short-axis display width for portrait→landscape coordinate transform.
    display_width: u16,
}

#[cfg(feature = "stm32h747i_disco")]
/// Dummy pin used when no interrupt line is supplied.
pub struct DummyPin;

#[cfg(feature = "stm32h747i_disco")]
impl embedded_hal::digital::ErrorType for DummyPin {
    type Error = core::convert::Infallible;
}

#[cfg(feature = "stm32h747i_disco")]
impl InputPin for DummyPin {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

#[cfg(all(
    feature = "stm32h747i_disco",
    any(target_arch = "arm", target_arch = "aarch64")
))]
/// Initialize I2C4 on PD12/PD13 at 400 kHz for the FT5336 touch controller.
pub fn init_touch_i2c(
    i2c4: stm32h7xx_hal::pac::I2C4,
    gpiod: stm32h7xx_hal::gpio::gpiod::Parts,
    i2c4_rec: stm32h7xx_hal::rcc::rec::I2c4,
    clocks: &stm32h7xx_hal::rcc::CoreClocks,
) -> stm32h7xx_hal::i2c::I2c<stm32h7xx_hal::pac::I2C4> {
    use stm32h7xx_hal::prelude::*;
    let _scl = gpiod.pd12.into_alternate_open_drain::<4>();
    let _sda = gpiod.pd13.into_alternate_open_drain::<4>();
    stm32h7xx_hal::i2c::I2c::i2c4(i2c4, 400.kHz(), i2c4_rec, clocks)
}

#[cfg(feature = "stm32h747i_disco")]
impl<I2C> Stm32h747iDiscoInput<I2C, DummyPin>
where
    I2C: I2c<SevenBitAddress>,
{
    /// Create a new input driver from an initialized I²C peripheral without an
    /// interrupt line. The controller is polled on each call to
    /// [`InputDevice::poll`].
    /// Create a new input driver with display width for coordinate transform.
    ///
    /// `display_width` is the short axis (480 for the H747I-DISCO).
    /// Touch coordinates are transformed from portrait to landscape internally.
    pub fn new(i2c: I2C, display_width: u16) -> Self {
        Self {
            touch: Ft5336::new(i2c),
            int: DummyPin,
            last: None,
            last_count: 0,
            display_width,
        }
    }
}

#[cfg(feature = "stm32h747i_disco")]
impl<I2C, INT> Stm32h747iDiscoInput<I2C, INT>
where
    I2C: I2c<SevenBitAddress>,
    INT: InputPin,
{
    /// Create a new input driver using an interrupt line.
    ///
    /// `display_width` is the short axis (480 for the H747I-DISCO).
    pub fn new_with_int(i2c: I2C, int: INT, display_width: u16) -> Self {
        Self {
            touch: Ft5336::new(i2c),
            int,
            last: None,
            last_count: 0,
            display_width,
        }
    }

    fn int_active(&mut self) -> bool {
        self.int.is_low().unwrap_or(true)
    }
}

#[cfg(feature = "stm32h747i_disco")]
impl<I2C, INT> InputDevice for Stm32h747iDiscoInput<I2C, INT>
where
    I2C: I2c<SevenBitAddress>,
    INT: InputPin,
{
    fn poll(&mut self) -> Option<Event> {
        if !self.int_active() {
            return None;
        }
        let dw = self.display_width as i32;
        let (count, raw) = self.touch.read_touches().ok()?;

        // Multi-touch path: 2+ contacts → emit Event::Touch
        if count >= 2 {
            let mut points = [TouchPoint::default(); MAX_TOUCH_POINTS];
            for i in 0..count as usize {
                let (id, flag, x, y) = raw[i];
                // Transform portrait → landscape
                points[i] = TouchPoint {
                    id,
                    x: y as i32,
                    y: dw - 1 - x as i32,
                    state: match flag {
                        0 => TouchState::Down,
                        1 => TouchState::Up,
                        _ => TouchState::Contact,
                    },
                };
            }
            // Track first point for transition back to single-pointer
            let (_, _, x0, y0) = raw[0];
            self.last = Some((x0, y0));
            self.last_count = count;
            return Some(Event::Touch { count, points });
        }

        // Single-touch path: 0–1 contacts → legacy PointerDown/Up/Move
        let touch = if count == 1 {
            let (_, _, x, y) = raw[0];
            Some((x, y))
        } else {
            None
        };

        let was_multi = self.last_count >= 2;
        self.last_count = count;

        // Helper: portrait (px, py) → landscape (py, dw-1-px)
        let to_landscape = |px: u16, py: u16| -> (i32, i32) { (py as i32, dw - 1 - px as i32) };

        match (touch, self.last) {
            (Some((x, y)), Some((lx, ly))) => {
                self.last = Some((x, y));
                if was_multi {
                    let (lx, ly) = to_landscape(x, y);
                    Some(Event::PointerDown { x: lx, y: ly })
                } else if (x, y) != (lx, ly) {
                    let (lx, ly) = to_landscape(x, y);
                    Some(Event::PointerMove { x: lx, y: ly })
                } else {
                    None
                }
            }
            (Some((x, y)), None) => {
                self.last = Some((x, y));
                let (lx, ly) = to_landscape(x, y);
                Some(Event::PointerDown { x: lx, y: ly })
            }
            (None, Some((lx, ly))) => {
                self.last = None;
                let (lx, ly) = to_landscape(lx, ly);
                Some(Event::PointerUp { x: lx, y: ly })
            }
            (None, None) => None,
        }
    }
}
