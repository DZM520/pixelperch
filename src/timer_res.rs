//! Raises Windows' timer resolution to 1 ms while an animation runs.
//!
//! `SetTimer` is millisecond-based, but without this a timer fires only on the
//! system tick (about every 15.6 ms), so a 16 ms animation timer arrives late
//! and unevenly. Holding a `Scope` makes animation frames land on time and is
//! dropped as soon as nothing moves, so idle power use is untouched.

use std::sync::atomic::{AtomicU32, Ordering};

#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(uPeriod: u32) -> u32;
    fn timeEndPeriod(uPeriod: u32) -> u32;
}

static ACTIVE: AtomicU32 = AtomicU32::new(0);

/// Keeps the 1 ms timer resolution until dropped.
pub struct Scope;

impl Scope {
    pub fn new() -> Self {
        if ACTIVE.fetch_add(1, Ordering::AcqRel) == 0 {
            unsafe {
                timeBeginPeriod(1);
            }
        }
        Scope
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        if ACTIVE.fetch_sub(1, Ordering::AcqRel) == 1 {
            unsafe {
                timeEndPeriod(1);
            }
        }
    }
}