//! Managed `'static` buffers in linker-placed memory (DISCO ERRATA-006).
//!
//! DMA engines often need buffers in a specific RAM block (BDMA on the
//! STM32H747 reaches only SRAM4). Instead of building `&'static mut` slices
//! from fixed addresses at each use, a board places a [`StaticRegion`] in a
//! linker section and exposes it through one [`ClaimOnce`], which hands out the
//! buffer exactly once. The `unsafe` obligation sits at the single definition
//! site, not at every caller.
//!
//! ```ignore
//! use rlvgl_platform::hwcore::static_region::{ClaimOnce, StaticRegion};
//!
//! #[unsafe(link_section = ".sram4_dma")]
//! static PDM_MEM: StaticRegion<[[u16; 512]; 2]> = StaticRegion::uninit();
//! // SAFETY: PDM_MEM is private to this module and named by no other ClaimOnce.
//! pub static PDM_BANKS: ClaimOnce<[[u16; 512]; 2]> = unsafe { ClaimOnce::new(&PDM_MEM) };
//!
//! let [bank0, bank1] = PDM_BANKS.claim([[0; 512]; 2]).expect("claimed once");
//! ```
//!
//! The region may live in a `NOLOAD` section: [`ClaimOnce::claim`] writes the
//! initial value, and the claim flag lives in the [`ClaimOnce`] itself, which
//! belongs in ordinary zero-initialized memory so it is clear after every reset.

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
// `portable-atomic`, as in `hwcore::isr`: `core::sync::atomic::AtomicBool` has
// no `swap` on targets without atomic read-modify-write
// (`riscv32imc-unknown-none-elf`), and this module is built for every target.
use portable_atomic::{AtomicBool, Ordering};

/// Uninitialized storage for one `T`, meant to be placed with
/// `#[link_section]`. Reachable only through a [`ClaimOnce`].
pub struct StaticRegion<T>(UnsafeCell<MaybeUninit<T>>);

// SAFETY: the storage is only reached through `ClaimOnce::claim`, which hands
// out at most one `&'static mut T` (its atomic flag), and `ClaimOnce::new`'s
// contract forbids a second `ClaimOnce` over the same region. `T: Send` because
// that reference may be used from another context than the one that claimed it.
unsafe impl<T: Send> Sync for StaticRegion<T> {}

impl<T> StaticRegion<T> {
    /// Uninitialized storage; `NOLOAD`-section friendly.
    pub const fn uninit() -> Self {
        Self(UnsafeCell::new(MaybeUninit::uninit()))
    }
}

/// Hands out a [`StaticRegion`]'s storage as `&'static mut T` exactly once.
pub struct ClaimOnce<T: 'static> {
    claimed: AtomicBool,
    region: &'static StaticRegion<T>,
}

impl<T: 'static> ClaimOnce<T> {
    /// Wrap `region`.
    ///
    /// # Safety
    ///
    /// No other `ClaimOnce` may wrap the same `region`, and nothing else may
    /// read or write the region's memory (including DMA set up by other code)
    /// except through the reference [`Self::claim`] returns.
    pub const unsafe fn new(region: &'static StaticRegion<T>) -> Self {
        Self {
            claimed: AtomicBool::new(false),
            region,
        }
    }

    /// Initialize the storage with `init` and return it, or `None` if it was
    /// already claimed.
    pub fn claim(&self, init: T) -> Option<&'static mut T> {
        if self.claimed.swap(true, Ordering::AcqRel) {
            return None;
        }
        // SAFETY: the swap above returned `false` exactly once for this
        // `ClaimOnce`, and `new`'s contract makes it the only path to the
        // region, so this is the only reference to the storage, for `'static`.
        Some(unsafe { (*self.region.0.get()).write(init) })
    }

    /// Whether the storage has been claimed.
    pub fn is_claimed(&self) -> bool {
        self.claimed.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::{ClaimOnce, StaticRegion};

    static REGION: StaticRegion<[u16; 4]> = StaticRegion::uninit();
    // SAFETY: REGION is named by this ClaimOnce only.
    static BUF: ClaimOnce<[u16; 4]> = unsafe { ClaimOnce::new(&REGION) };

    #[test]
    fn claim_succeeds_once_and_initializes() {
        assert!(!BUF.is_claimed());
        let buf = BUF.claim([7; 4]).expect("first claim");
        assert_eq!(*buf, [7; 4]);
        buf[0] = 1;
        assert!(BUF.is_claimed());
        assert!(BUF.claim([0; 4]).is_none(), "a second claim must fail");
        assert_eq!(
            buf[0], 1,
            "a failed claim must not reinitialize the storage"
        );
    }

    #[test]
    fn claimed_array_splits_into_owned_banks() {
        static BANKS_MEM: StaticRegion<[[u16; 3]; 2]> = StaticRegion::uninit();
        // SAFETY: BANKS_MEM is named by this ClaimOnce only.
        static BANKS: ClaimOnce<[[u16; 3]; 2]> = unsafe { ClaimOnce::new(&BANKS_MEM) };
        let [a, b] = BANKS.claim([[0; 3]; 2]).unwrap();
        a[0] = 1;
        b[2] = 2;
        let (a, b): (&'static mut [u16], &'static mut [u16]) = (a, b);
        assert_eq!((a[0], b[2], a.len()), (1, 2, 3));
    }
}
