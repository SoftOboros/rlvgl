//! CM7-owned SRAM4 buffers (DISCO ERRATA-006 stage A).
//!
//! `memory.x` gives CM7 the first 8 KB of D3 SRAM4 as named regions and CM4
//! the rest. The microphone PDM banks (BDMA reaches only SRAM4) and the PCM
//! scratch buffer live in linker-placed sections there and are handed out once
//! through [`ClaimOnce`], so no caller builds them from raw addresses.

use rlvgl_platform::hwcore::static_region::{ClaimOnce, StaticRegion};

/// Halfwords per PDM bank.
pub const PDM_BUF_LEN: usize = 512;
/// `i16` samples in the PCM scratch buffer.
pub const PCM_OUT_LEN: usize = 1080;

/// The two PDM banks, placed at `0x3800_0800` (`.sram4_dma`, region `D3_DMA`).
#[unsafe(link_section = ".sram4_dma")]
static PDM_MEM: StaticRegion<[[u16; PDM_BUF_LEN]; 2]> = StaticRegion::uninit();

/// PCM scratch, placed at `0x3800_1000` (`.sram4_scratch`, region `D3_SCRATCH`).
#[unsafe(link_section = ".sram4_scratch")]
static PCM_MEM: StaticRegion<[i16; PCM_OUT_LEN]> = StaticRegion::uninit();

/// The PDM banks; claim once and hand both to `MicCapture::init`.
// SAFETY: PDM_MEM is private to this module and named by no other ClaimOnce;
// `D3_DMA` holds only this section, so no other code addresses that memory.
pub static PDM_BANKS: ClaimOnce<[[u16; PDM_BUF_LEN]; 2]> = unsafe { ClaimOnce::new(&PDM_MEM) };

/// The PCM scratch buffer; claim once and keep it for the program's life.
// SAFETY: PCM_MEM is private to this module and named by no other ClaimOnce;
// `D3_SCRATCH` holds only this section.
pub static PCM_OUT: ClaimOnce<[i16; PCM_OUT_LEN]> = unsafe { ClaimOnce::new(&PCM_MEM) };
