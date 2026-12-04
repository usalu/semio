#![allow(dead_code)]
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🔏️digest-and-json/🦀️.rs"]
mod mcp_digest;

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct Count;
static LARGEST_REQUEST: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LARGEST_REQUEST.fetch_max(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        unsafe { System.dealloc(address, layout) }
    }
    unsafe fn realloc(&self, address: *mut u8, layout: Layout, bytes: usize) -> *mut u8 {
        LARGEST_REQUEST.fetch_max(bytes, Ordering::Relaxed);
        unsafe { System.realloc(address, layout, bytes) }
    }
}

#[global_allocator]
static ALLOCATOR: Count = Count;

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let rounds = std::env::args().nth(2).unwrap().parse::<usize>().unwrap();
    let input: Vec<u8> = (0..count).map(|offset| ((offset * 37 + 11) & 255) as u8).collect();
    LARGEST_REQUEST.store(0, Ordering::Relaxed);
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(mcp_digest::sha256(black_box(&input)));
    }
    let elapsed = start.elapsed().as_nanos();
    let largest = LARGEST_REQUEST.load(Ordering::Relaxed);
    println!("{count} {rounds} {elapsed} {largest} {}", mcp_digest::sha256_hex(&input));
}
