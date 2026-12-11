//! 🧪️ Measures the standalone native glyph-gap allocation pattern using the current field layout.
use std::{alloc::{GlobalAlloc,Layout,System},hint::black_box,mem::{ManuallyDrop,MaybeUninit},sync::atomic::{AtomicUsize,Ordering},time::Instant};
struct Count;
static CALLS:AtomicUsize=AtomicUsize::new(0);
static REQUESTED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count{
 unsafe fn alloc(&self,layout:Layout)->*mut u8{CALLS.fetch_add(1,Ordering::Relaxed);REQUESTED.fetch_add(layout.size(),Ordering::Relaxed);unsafe{System.alloc(layout)}}
 unsafe fn dealloc(&self,ptr:*mut u8,layout:Layout){unsafe{System.dealloc(ptr,layout)}}
 unsafe fn realloc(&self,ptr:*mut u8,layout:Layout,size:usize)->*mut u8{CALLS.fetch_add(1,Ordering::Relaxed);REQUESTED.fetch_add(size,Ordering::Relaxed);unsafe{System.realloc(ptr,layout,size)}}
}
#[global_allocator]static ALLOC:Count=Count;
#[derive(Clone,Copy)]struct UnicodeProperty{combining_class:u8,category:u8,bidi:u8,joining:u8,grapheme:u8,flags:u8,script:u32}
#[derive(Clone,Copy)]struct FontMappedScalar{glyph:u16,scalar:u32,source_at:usize,property:UnicodeProperty}
#[repr(transparent)]#[derive(Clone,Copy)]struct GlyphSlot(MaybeUninit<FontMappedScalar>);
fn once(maximum:usize,used:usize)->(usize,usize){
 let mut slots:Vec<GlyphSlot>=Vec::new();
 slots.try_reserve_exact(maximum).expect("native workspace reserve");
 unsafe{slots.set_len(maximum)}
 let pointer=slots.as_ptr().cast::<FontMappedScalar>();let capacity=slots.capacity();
 for at in 0..used{
  slots[at].0.write(FontMappedScalar{glyph:at as u16,scalar:0x61,source_at:at,property:UnicodeProperty{combining_class:0,category:28,bidi:0,joining:0,grapheme:12,flags:0,script:0}});
 }
 let mut slots=ManuallyDrop::new(slots);
 let result=unsafe{Vec::from_raw_parts(slots.as_mut_ptr().cast::<FontMappedScalar>(),used,capacity)};
 assert_eq!(result.as_ptr(),pointer);assert_eq!(result.capacity(),capacity);
 for (at,value) in result.iter().enumerate(){assert_eq!(value.glyph,at as u16);black_box((value.scalar,value.source_at,value.property.combining_class,value.property.category,value.property.bidi,value.property.joining,value.property.grapheme,value.property.flags,value.property.script));}
 black_box(&result);(capacity,capacity*std::mem::size_of::<GlyphSlot>())
}
fn main(){
 let count=20000usize;println!("slot_bytes={} slot_align={} iterations={count}",std::mem::size_of::<GlyphSlot>(),std::mem::align_of::<GlyphSlot>());
 for used in [1,4,16]{
  for maximum in [16,65536]{
   for _ in 0..128{black_box(once(maximum,used));}
   let mut samples=Vec::with_capacity(count);
   let a=CALLS.load(Ordering::Relaxed);let b=REQUESTED.load(Ordering::Relaxed);let start=Instant::now();
   for _ in 0..count{let t=Instant::now();black_box(once(maximum,used));samples.push(t.elapsed().as_nanos());}
   let elapsed=start.elapsed().as_nanos();let calls=CALLS.load(Ordering::Relaxed)-a;let requested=REQUESTED.load(Ordering::Relaxed)-b;samples.sort_unstable();
   println!("used={used} maximum={maximum} capacity={} requested_per_iter={} alloc_calls_per_iter={:.3} total_ms={:.3} mean_ns={:.1} p50_ns={} p95_ns={}",once(maximum,used).0,requested/count,calls as f64/count as f64,elapsed as f64/1e6,elapsed as f64/count as f64,samples[count/2],samples[count*95/100]);
  }
 }
}
