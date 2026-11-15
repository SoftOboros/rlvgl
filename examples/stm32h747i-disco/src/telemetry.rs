//! Fixed-address telemetry words read with probe-rs (DISCO ERRATA-006 stage B).
//!
//! `memory.x` reserves the CM7 telemetry regions and places no section in
//! them: `D3_TELEM` (`0x3800_0000`..`0x07FF`), `D3_STATS`
//! (`0x3800_1C00`..`0x1FFF`) and `D1_DIAG` (`0x2407_0000`..`0x01FF`, written by
//! `rlvgl-platform`'s `disco_diag`). A [`Slot`] names one word there; its
//! address is checked against those regions, at compile time for constants,
//! so word access needs no `unsafe` at the call site. Addresses are part of the
//! probe tooling's contract and must not move.
//!
//! The FreeRTOS SVCall/PendSV counters in `freertos/src/ffi_shims.c` write
//! `0x3800_0600` and `0x3800_0604` from assembly; they mirror [`FAULT_TICK`]'s
//! neighbours and stay in C.
//!
//! Known overlaps, kept because tooling reads them where they are (DISCO
//! ERRATA-006): `0x3800_0640`/`0x0644` are both the main loop's LTDC status and
//! event count and `config_menu`'s touch X/Y; `0x3800_0664` is both the boot
//! progress marker and `config_menu`'s last X.

/// Regions `memory.x` reserves for telemetry: (start, end exclusive).
const REGIONS: [(u32, u32); 3] = [
    (0x3800_0000, 0x3800_0800), // D3_TELEM
    (0x3800_1C00, 0x3800_2000), // D3_STATS
    (0x2407_0000, 0x2407_0200), // D1_DIAG
];

const fn in_regions(addr: u32) -> bool {
    let mut i = 0;
    while i < REGIONS.len() {
        if addr >= REGIONS[i].0 && addr + 4 <= REGIONS[i].1 {
            return true;
        }
        i += 1;
    }
    false
}

/// One 32-bit telemetry word at a fixed, linker-reserved address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot(u32);

impl Slot {
    /// The word at `addr`. Panics (at compile time for constants) unless `addr`
    /// is word-aligned and inside a reserved telemetry region.
    pub const fn at(addr: u32) -> Self {
        assert!(addr % 4 == 0, "telemetry slot must be word-aligned");
        assert!(
            in_regions(addr),
            "telemetry slot outside the reserved regions (memory.x)"
        );
        Self(addr)
    }

    /// The word `index` words after this one; panics if it leaves the regions.
    pub const fn word(self, index: u32) -> Self {
        Self::at(self.0 + index * 4)
    }

    /// The slot's address.
    pub const fn addr(self) -> u32 {
        self.0
    }

    /// Volatile write of `val`.
    #[inline(always)]
    pub fn write(self, val: u32) {
        // SAFETY: `at` checked that the word is aligned and inside a region
        // `memory.x` reserves for telemetry, where no section is placed, so no
        // Rust object lives there; a 32-bit store is atomic on the CM7, so a
        // concurrent probe read sees either value.
        unsafe { (self.0 as *mut u32).write_volatile(val) } // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
    }

    /// Volatile read.
    #[inline(always)]
    pub fn read(self) -> u32 {
        // SAFETY: as for `write`; the word is always mapped RAM.
        unsafe { (self.0 as *const u32).read_volatile() } // rlvgl-discipline: allow(raw_addr_cast) allow(raw_mmio_cast)
    }
}

/// Main-loop fault-tick word (`0x3800_0600`); the FreeRTOS shims count SVCall
/// and PendSV here and in the next word.
pub const FAULT_TICK: Slot = Slot::at(0x3800_0600);
