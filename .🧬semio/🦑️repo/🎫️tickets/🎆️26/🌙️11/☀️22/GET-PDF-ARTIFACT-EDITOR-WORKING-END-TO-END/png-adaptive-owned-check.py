from pathlib import Path
import math
import re
import struct
import zlib

root=Path(__file__).parent
source=Path("🧰️framework/🔨️modules/🔲️pixels/🧮️png-filters-and-samples/🦀️.rs").read_text()
native=[]
for name in ("paeth","filter_row","accumulate_scores","choose_filter"):
    match=re.search(r"^(?:pub\(super\) )?fn "+name+r"\([\s\S]+?\n}\n",source,re.M)
    assert match,name
    native.append(match.group().replace("pub(super) fn","fn"))

harness=r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counter;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { unsafe { System.dealloc(pointer,layout) } }
}
#[global_allocator]
static COUNTER: Counter = Counter;

fn rgba(width:usize,height:usize,mode:usize)->Vec<u8>{
    (0..width*height*4).map(|pos| match mode {
        0=>0,
        1=>(pos*31) as u8,
        2=>((pos*27+pos/13)*73+51) as u8,
        _=>if pos%4==3 {255} else {(pos/width) as u8}
    }).collect()
}

fn run(width:usize,height:usize,mode:usize,work:usize,capacity:usize)->Vec<u8> {
    let source=rgba(width,height,mode);
    let stride=width*4;
    let mut expected=Vec::new();
    for row in 0..height {
        let cur=&source[row*stride..(row+1)*stride];
        let prev=if row==0 {None} else {Some(&source[(row-1)*stride..row*stride])};
        let mut filtered=vec![0;stride];
        expected.push(choose_filter(cur,prev,4,&mut filtered));
        expected.extend(filtered);
    }
    let mut input=Some(source);
    let mut codec=OwnedFilter::new(&mut input,width,height).ok().unwrap();
    assert!(input.is_none());
    let mut chunks=Vec::with_capacity(expected.len());
    let mut buffer=vec![0x9d;capacity+3];
    let mut spent=0;
    let mut max_completed=0;
    loop {
        buffer.fill(0x9d);
        let before=ALLOCATIONS.load(Relaxed);
        let receipt=codec.advance(work,&mut buffer[..capacity]).unwrap();
        assert_eq!(before,ALLOCATIONS.load(Relaxed),"filter allocated during advance");
        assert!(receipt.work<=work && receipt.output<=capacity);
        assert!(buffer[receipt.output..].iter().all(|&b|b==0x9d));
        assert!(receipt.finished_pixels>=max_completed);
        max_completed=receipt.finished_pixels;
        spent+=receipt.work;
        chunks.extend_from_slice(&buffer[..receipt.output]);
        if receipt.done {break;}
        assert!(receipt.work>0 || receipt.output_blocked);
    }
    assert_eq!(spent,width*height*8+height);
    assert_eq!(max_completed,width*height);
    assert_eq!(codec.advance(1,&mut buffer),Err("complete"));
    assert_eq!(chunks,expected);
    chunks
}

fn main(){
    for (width,height,mode) in [(1,7,0),(17,5,1),(16384,2,2),(39,7,3)] {
        for (work,capacity) in [(1,1),(3,2),(257,7),(4096,23)] {
            run(width,height,mode,work,capacity);
        }
    }
    let mut input=Some(vec![0;4]);
    assert!(OwnedFilter::new(&mut input,usize::MAX,1).is_err());
    assert_eq!(input.as_ref().map(Vec::len),Some(4));
    let mut sample=OwnedFilter::new(&mut input,1,1).ok().unwrap();
    assert_eq!(sample.advance(10,&mut[]),Ok(FilterTurn{work:4,output_blocked:true,..Default::default()}));
    assert_eq!(sample.advance(100,&mut[]),Ok(FilterTurn{output_blocked:true,..Default::default()}));
    let mut tag=[0xff;1];
    let result=sample.advance(10,&mut tag).unwrap();
    assert_eq!((result.work,result.output,result.finished_pixels,result.output_blocked,tag),(1,1,0,true,[0]));
    sample.cancel();
    assert_eq!(sample.advance(10,&mut tag),Err("cancelled"));
    assert_eq!(tag,[0]);
    let path=std::env::args_os().nth(1).unwrap();
    std::fs::write(path,run(257,13,3,117,43)).unwrap();
    println!("16 exact filter walks, fixed-capacity writes, typed cancel and donor checks passed");
}
'''
folder=root/"🗑️generated"
output=folder/"png-adaptive-owned-check.rs"
output.write_text("\n".join(native)+ (root/"png-adaptive-owned.rs").read_text()+harness)

if __import__("sys").argv[1:]==["--verify"]:
    import pymupdf
    width,height=257,13
    filtered=(folder/"png-adaptive-owned-wire.raw").read_bytes()
    source=bytes(255 if i%4==3 else (i//width)&255 for i in range(width*height*4))
    stride=width*4
    prev=bytes(stride)
    loaded=[]
    for row in range(height):
        tag=filtered[row*(stride+1)]
        out=bytearray(stride)
        for column,val in enumerate(filtered[row*(stride+1)+1:(row+1)*(stride+1)]):
            a=out[column-4] if column>=4 else 0
            b=prev[column]
            c=prev[column-4] if column>=4 else 0
            correction=a+b-c
            paeth=min((a,b,c),key=lambda component:abs(correction-component))
            out[column]=(val+(0,a,b,(a+b)//2,paeth)[tag])&255
        prev=out
        loaded.append(out)
    assert b"".join(loaded)==source
    def chunk(tag,body):
        return struct.pack(">I",len(body))+tag+body+struct.pack(">I",zlib.crc32(tag+body))
    payload=zlib.compress(filtered)
    png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",width,height,8,6,0,0,0))
    png+=b"".join(chunk(b"IDAT",payload[i:i+37]) for i in range(0,len(payload),37))+chunk(b"IEND",b"")
    pix=pymupdf.Pixmap(png)
    assert (pix.width,pix.height,pix.n)==(width,height,4)
    assert pix.samples==source
    print("Independent RGBA scanline reversal, zlib, and PyMuPDF PNG agreed")
