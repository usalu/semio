from pathlib import Path
import math
import re
import struct
import sys
import zlib

root=Path(__file__).parent
state=root/"🗑️generated"
source=Path("🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith("//!"))
source=source.replace("pub(super) const ZLIB_ENCODE_BLOCK","const ZLIB_ENCODE_BLOCK").replace("pub(super) struct ZlibEncodeCursor","struct ZlibEncodeCursor").replace("pub(super) fn ","fn ")
filters=Path("🧰️framework/🔨️modules/🔲️pixels/🧮️png-filters-and-samples/🦀️.rs").read_text()
exact=[]
for name in ("paeth","filter_row","accumulate_scores","choose_filter"):
    match=re.search(r"^(?:pub\(super\) )?fn "+name+r"\([\s\S]+?\n}\n",filters,re.M)
    assert match,name
    exact.append(match.group().replace("pub(super) fn","fn"))
history="#[derive(Debug,PartialEq,Eq)] enum HistoryError { Extent, Finished, Allocation }"
harness=r'''
fn rgba(width:usize,height:usize)->Vec<u8> {
    (0..width*height*4).map(|pos|if pos%4==3 {255} else {((pos*37+pos/13)*53+11) as u8}).collect()
}
fn filtered(source:&[u8],width:usize,height:usize)->Vec<u8> {
    let stride=width*4;
    let mut expected=Vec::new();
    for row in 0..height {
        let cur=&source[row*stride..(row+1)*stride];
        let previous=if row==0 {None} else {Some(&source[(row-1)*stride..row*stride])};
        let mut bytes=vec![0;stride];
        expected.push(choose_filter(cur,previous,4,&mut bytes));
        expected.extend(bytes);
    }
    expected
}
fn read_idat(png:&[u8])->Vec<u8> {
    let mut position=8;
    let mut result=Vec::new();
    while position<png.len() {
        let length=u32::from_be_bytes(png[position..position+4].try_into().unwrap()) as usize;
        if &png[position+4..position+8]==b"IDAT" {
            result.extend_from_slice(&png[position+8..position+8+length]);
        }
        position+=length+12;
    }
    result
}
fn test(width:usize,height:usize,block:usize,work:usize)->Vec<u8> {
    let pixels=rgba(width,height);
    let canonical=filtered(&pixels,width,height);
    let mut reference=RetainedCursor::new(canonical.len()).unwrap();
    let mut required=Vec::new();
    let mut limit=0;
    for slice in canonical.chunks(block) {
        limit+=slice.len();
        reference.push(slice,limit==canonical.len(),&mut required).unwrap();
    }
    let mut donor=Some(pixels);
    let mut png=PagedPng::new(&mut donor,width as u32,height as u32,block,512*1024).ok().unwrap();
    assert!(donor.is_none());
    assert_eq!(png.advance(0),Ok((0,false)));
    let mut turns=0;
    loop {
        assert!(png.result().is_none(),"partial output escaped");
        let (spent,done)=png.advance(work).unwrap();
        assert!((1..=work).contains(&spent));
        turns+=1;
        assert!(turns < 8_000_000);
        assert!(png.compressor.compressed.len() <= (block * 9 + 24) / 8 + 6);
        if done {break;}
    }
    let output=png.result().unwrap();
    let actual=read_idat(output);
    assert_eq!(actual,required);
    assert_eq!(zlib_decompress(&actual).unwrap(),canonical);
    let kept=output.to_vec();
    assert_eq!(png.advance(1),Err(FrameError::Finished));
    assert_eq!(png.result().unwrap(),kept);
    assert_eq!(png.take_result(kept.len()-1),Ok(None));
    assert_eq!(png.take_result(kept.len()),Ok(Some(kept.clone())));
    assert!(png.result().is_none());
    assert_eq!(png.take_result(usize::MAX),Err(FrameError::Transferred));
    kept
}
fn aggregate() {
    let source=rgba(17,21);
    let mut ungrouped=Some(source.clone());
    let mut grouped=Some(source.clone());
    let mut limited=Some(source);
    let mut direct=PagedPng::new(&mut ungrouped,17,21,257,2_000_000).ok().unwrap();
    let mut joined=PagedPng::new(&mut grouped,17,21,257,2_000_000).ok().unwrap();
    let mut control=PagedPng::new(&mut limited,17,21,257,34).ok().unwrap();
    while !direct.advance(251).unwrap().1 {}
    assert_eq!(joined.advance_budget(0),Ok((0,false)));
    let mut turns=0;
    loop {
        let (spent,done)=joined.advance_budget(751).unwrap();
        assert!((1..=751).contains(&spent));
        turns+=1;
        if done{break;}
    }
    assert!(turns>1);
    assert_eq!(joined.result(),direct.result());
    let (why,spent)=control.advance_budget(100_000).unwrap_err();
    assert_eq!(why,FrameError::OutputCapacity);
    assert!(spent>0&&spent<100_000);
    assert!(control.result().is_none());
    assert_eq!(control.take_result(usize::MAX),Err(FrameError::Incomplete));
    control.cancel();
    assert_eq!(control.take_result(usize::MAX),Err(FrameError::Cancelled));
}
fn main(){
    let output=std::env::args_os().nth(1).unwrap();
    if std::env::args().nth(2).as_deref()==Some("large") {
        let (width,height)=(10_000,4_000);
        let mut pixels=vec![0;width*height*4];
        for pixel in pixels.chunks_exact_mut(4) { pixel.copy_from_slice(&[9,18,27,255]); }
        let mut input=Some(pixels);
        let mut png=PagedPng::new(&mut input,width as u32,height as u32,4096,8*1024*1024).ok().unwrap();
        assert!(input.is_none());
        let start=std::time::Instant::now();
        let mut turns=0;
        loop {
            let (spent,done)=png.advance(16384).unwrap();
            assert!((1..=16384).contains(&spent));
            turns+=1;
            if done {break;}
        }
        let result=png.result().unwrap();
        println!("40,000,000 pixels, {turns} turns, {} output bytes in {:?}",result.len(),start.elapsed());
        std::fs::write(output,result).unwrap();
        return;
    }
    aggregate();
    test(7,5,1,1);
    test(21,3,7,3);
    test(32,21,257,17);
    let png=test(271,11,4096,128);
    std::fs::write(output,png).unwrap();
    let mut invalid=Some(vec![0;4]);
    assert!(matches!(PagedPng::new(&mut invalid,1,2,7,100),Err(FrameError::Extent)));
    assert_eq!(invalid.as_ref().map(Vec::len),Some(4));
    let mut pending=Some(rgba(7,5));
    let mut png=PagedPng::new(&mut pending,7,5,16,34).ok().unwrap();
    loop {
        let old=png.output.bytes.clone();
        let compressed=png.compressor.compressed.clone();
        match png.advance(17) {
            Ok((_,false))=>{},
            Err(FrameError::OutputCapacity)=>{
                assert_eq!(png.output.bytes,old);
                assert_eq!(png.compressor.compressed,compressed);
                break;
            }
            other=>panic!("expected size refusal {other:?}"),
        }
    }
    assert!(png.result().is_none());
    png.cancel();
    assert_eq!(png.advance(17),Err(FrameError::Cancelled));
    assert!(png.result().is_none()&&png.output.bytes.is_empty());
    assert!(png.filter.is_none()&&png.block.is_none()&&png.compressor.history.is_none());
    println!("4 paced PNG pipelines matched the retained encoder, with exact budget and cancellation controls");
}
'''
pieces=[source,history,*exact]
for name in ("retained.rs","match-search.rs","compact.rs","sliced-frame.rs"):
    pieces.append((root/"png-history"/name).read_text())
for name in ("png-adaptive-owned.rs","png-stream-owned-orchestration.rs"):
    pieces.append((root/name).read_text())
(state/"png-stream-owned-orchestration-check.rs").write_text("\n".join(pieces+[harness]))

if sys.argv[1:]==["--verify"]:
    import pymupdf
    png=(state/"png-stream-owned-orchestration-fixture.png").read_bytes()
    assert png[:8]==b"\x89PNG\r\n\x1a\n"
    position=8
    types=[]
    raw=bytearray()
    decoder=zlib.decompressobj()
    while position<len(png):
        size=struct.unpack_from(">I",png,position)[0]
        marker=png[position+4:position+8]
        payload=png[position+8:position+8+size]
        checksum=struct.unpack_from(">I",png,position+8+size)[0]
        assert checksum==zlib.crc32(marker+payload)
        types.append(marker)
        if marker==b"IDAT":
            raw.extend(decoder.decompress(payload))
        position+=size+12
    raw.extend(decoder.flush())
    assert position==len(png) and types[0]==b"IHDR" and types[-1]==b"IEND"
    assert types.count(b"IDAT")>=2 and decoder.eof and not decoder.unused_data
    width,height=271,11
    assert len(raw)==height*(width*4+1)
    expected=bytes(255 if i%4==3 else ((i*37+i//13)*53+11)&255 for i in range(width*height*4))
    pix=pymupdf.Pixmap(png)
    assert (pix.width,pix.height,pix.n)==(width,height,4)
    assert pix.samples==expected
    print(f"Independent zlib, CRC and PyMuPDF verified {types.count(b'IDAT')} IDAT chunks and {len(expected)} exact RGBA bytes")
