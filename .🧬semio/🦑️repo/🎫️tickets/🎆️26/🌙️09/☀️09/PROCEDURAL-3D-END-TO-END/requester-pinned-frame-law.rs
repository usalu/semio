//! 📌️ Compares immediate polling of the same large future by value and through its pinned address.

#[path = "../../../../../../../🧰️framework/🔨️modules/⏳️async/🔂️poll/🦀️.rs"]
mod shared_poll;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

unsafe extern "C" {
    fn observe_payload(value: *mut u8) -> bool;
}

#[repr(C)]
pub struct Frame {
    payload: [u8; 55_600],
}

impl Future for Frame {
    type Output = u8;

    #[inline(never)]
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        if unsafe { observe_payload(self.payload.as_mut_ptr()) } {
            Poll::Ready(self.payload[0])
        } else {
            Poll::Pending
        }
    }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn value_poll(frame: Frame) -> u8 {
    shared_poll::resolve_ready(frame)
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn pinned_poll(frame: Pin<&mut Frame>) -> u8 {
    shared_poll::resolve_ready(frame)
}

#[unsafe(no_mangle)]
pub fn value_at_construction(seed: u8) -> u8 {
    value_poll(Frame { payload: [seed; 55_600] })
}

#[unsafe(no_mangle)]
pub fn pin_at_construction(seed: u8) -> u8 {
    pinned_poll(std::pin::pin!(Frame { payload: [seed; 55_600] }))
}
