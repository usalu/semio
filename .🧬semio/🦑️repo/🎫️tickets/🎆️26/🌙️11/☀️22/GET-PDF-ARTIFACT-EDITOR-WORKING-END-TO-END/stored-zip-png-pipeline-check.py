from pathlib import Path
import json
import re
import struct
import subprocess
import sys
import tempfile
import zipfile
import zlib

import fitz

root=Path(__file__).parent
png_lib=Path("🧰️framework/🔨️modules/🔲️pixels")
source=(png_lib/"🗜️deflate/🦀️.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith("//!"))
source=source.replace("pub(super) const ZLIB_ENCODE_BLOCK","const ZLIB_ENCODE_BLOCK").replace("pub(super) struct ZlibEncodeCursor","struct ZlibEncodeCursor").replace("pub(super) fn ","fn ")
filters=(png_lib/"🧮️png-filters-and-samples/🦀️.rs").read_text()
exact=[]
for name in ("paeth","accumulate_scores"):
    match=re.search(r"^(?:pub\(super\) )?fn "+name+r"\([\s\S]+?\n}\n",filters,re.M)
    assert match,name
    exact.append(match[0].replace("pub(super) fn","fn"))
raw_zip=Path("🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🦀️.rs").read_text()
crc=re.search(r"^const CRC_TABLE[\s\S]+?^\};$",raw_zip,re.M)[0]
crc+="\nfn crc_update(crc:u32, bytes:&[u8])->u32 { bytes.iter().fold(crc,|crc,&byte| CRC_TABLE[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8)) }"
history="#[derive(Debug,PartialEq,Eq)] enum HistoryError { Extent, Finished, Allocation }"

original=(root/"png-stream-owned-orchestration.rs").read_text()
error=original[:original.index("struct IdatOutput")]
png=original[original.index("struct PagedPng"):]
def replace(before, after):
    global png
    assert png.count(before)==1, before
    png=png.replace(before,after)
png=png.replace("PagedPng","SlotPng").replace("IdatOutput","PngSlot")
replace("    maximum_block: usize,\n}", "    maximum_block: usize,\n    drain_at: usize,\n}")
replace("input_done: false, cancelled: false, finished: false, maximum_block,", "input_done: false, cancelled: false, finished: false, maximum_block, drain_at: 0,")
replace("if budget == 0 {", "if budget == 0 || !self.output.pending().is_empty() {")
replace("""            self.output.frame(b"IDAT", &self.compressor.compressed)?;
            self.compressor.compressed.clear();
            return Ok((1, false));""","""            let room = budget.saturating_sub(12).min(PNG_SLOT_BYTES - 12);
            if room == 0 { return Ok((0, false)); }
            let end = (self.drain_at + room).min(self.compressor.compressed.len());
            self.output.put_frame(0, b"IDAT", &self.compressor.compressed[self.drain_at..end])?;
            let spent = end - self.drain_at + 12;
            self.drain_at = end;
            if self.drain_at == self.compressor.compressed.len() {
                self.compressor.compressed.clear();
                self.drain_at = 0;
            }
            return Ok((spent, false));""")
replace("""            self.output.frame(b"IEND", &[])?;
            self.filter = None;
            self.finished = true;
            return Ok((1, true));""","""            if budget < 12 { return Ok((0, false)); }
            self.output.put_frame(0, b"IEND", &[])?;
            self.finished = true;
            return Ok((12, true));""")
a=png.index("    fn result(")
b=png.index("    fn cancel(",a)
png=png[:a]+png[b:]
replace("            self.output.bytes = Vec::new();","            self.output.sent = self.output.length;")

harness=r'''
use std::io::Write;
use std::path::Path;
fn rgba(width:usize, height:usize)->Vec<u8> {
    let mut random=0x65ab4522u32;
    (0..width*height*4).map(|pos|{
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        if pos%4==3 {255} else {random as u8}
    }).collect()
}
fn frames(archive:&mut StoredZipStream, writer:&mut impl Write, phase:ZipPhase, buffer:&mut [u8]) {
    while archive.phase().unwrap()==phase {
        let n=archive.frame(buffer).unwrap();
        assert!(n>0);
        writer.write_all(&buffer[..n]).unwrap();
    }
}
fn run(root:&Path, budget:usize, write_window:usize) {
    let mut archive=StoredZipStream::new(2,8_000_000).unwrap();
    let mut out=std::fs::File::create(root.join(format!("pack-{budget}-{write_window}.zip"))).unwrap();
    let mut buffer=vec![0;write_window];
    for (number,width,height) in [(1,281,37),(2,67,45)] {
        let name=format!("page-{number}.png");
        archive.begin(name).unwrap();
        frames(&mut archive,&mut out,ZipPhase::Local,&mut buffer);
        let mut rgba=Some(rgba(width,height));
        let mut png=SlotPng::new(&mut rgba,width as u32,height as u32,4096,2_000_000).unwrap();
        let zero = png.advance(budget).unwrap();
        assert_eq!(zero,(0,false),"first packet must apply backpressure");
        let mut packets=0;
        let mut iterations=0;
        loop {
            let pending=png.output.pending();
            if !pending.is_empty() {
                assert!(pending.len()<=4096);
                if png.output.sent==0 {packets+=1;}
                let n=archive.payload(pending,&mut buffer).unwrap();
                assert!(n>0&&n<=write_window.min(4096));
                out.write_all(&buffer[..n]).unwrap();
                png.output.consume(n).unwrap();
                continue;
            }
            if png.finished {break;}
            let (work,_)=png.advance_budget(budget).unwrap();
            assert!(work>0&&work<=budget);
            iterations+=1;
            assert!(iterations<1_000_000);
        }
        assert!(packets>3);
        assert!(png.output.pending().is_empty());
        archive.end_entry().unwrap();
        frames(&mut archive,&mut out,ZipPhase::Descriptor,&mut buffer);
    }
    archive.begin_directory().unwrap();
    frames(&mut archive,&mut out,ZipPhase::Directory,&mut buffer);
    frames(&mut archive,&mut out,ZipPhase::End,&mut buffer);
    assert_eq!(archive.phase(),Ok(ZipPhase::Complete));
}
fn main() {
    let dirname=std::env::args_os().nth(1).unwrap();
    let work=Path::new(&dirname);
    run(work,17,7);
    run(work,4096,4096);
    let mut donor=Some(rgba(67,45));
    let mut png=SlotPng::new(&mut donor,67,45,4096,60).unwrap();
    let bytes=png.output.pending().len();
    assert!(matches!(png.output.consume(bytes+1),Err(FrameError::Extent)));
    assert_eq!(png.output.pending().len(),bytes);
    png.output.consume(bytes).unwrap();
    loop {
        if let Err((error,spent))=png.advance_budget(4096) {
            assert_eq!(error,FrameError::OutputCapacity);
            assert!(spent<4096);
            break;
        }
    }
    png.cancel();
    assert_eq!(png.advance(4096),Err(FrameError::Cancelled));
    assert!(png.output.pending().is_empty());
}
'''
pieces=[source,history,*exact,crc]
for name in ("retained.rs","match-search.rs","compact.rs","sliced-frame.rs"):
    pieces.append((root/"png-history"/name).read_text())
for name in ("png-adaptive-owned.rs","png-frame-slot.rs","stored-zip-stream.rs"):
    pieces.append((root/name).read_text())
paged = sys.argv[1:] == ["--paged"]
if paged:
    pages = r"""
struct PipelineRasterPages {
    pages: Vec<Vec<[u8; 4]>>,
    count: usize,
}

impl PipelineRasterPages {
    const PIXELS_PER_PAGE: usize = 131;

    fn generated(width: usize, height: usize) -> Self {
        let count = width * height;
        let mut pages = Vec::new();
        let mut value = 0x65ab4522u32;
        let mut offset = 0;
        while offset < count {
            let number = (count - offset).min(Self::PIXELS_PER_PAGE);
            let mut page = Vec::with_capacity(number);
            for _ in 0..number {
                let mut pixel = [0; 4];
                for channel in &mut pixel {
                    value ^= value << 13;
                    value ^= value >> 17;
                    value ^= value << 5;
                    *channel = value as u8;
                }
                pixel[3] = 255;
                page.push(pixel);
            }
            pages.push(page);
            offset += number;
        }
        Self {pages,count}
    }
}
impl RgbaSampleSource for PipelineRasterPages {
    fn pixel_count(&self) -> usize { self.count }
    fn pixel(&self, index: usize) -> Option<[u8;4]> {
        self.pages.get(index / Self::PIXELS_PER_PAGE)?.get(index % Self::PIXELS_PER_PAGE).copied()
    }
}
"""
    assert "filter: Option<OwnedFilter>" in png
    png=png.replace("filter: Option<OwnedFilter>", "filter: Option<PagedAdaptive<PipelineRasterPages>>")
    png=png.replace("donor: &mut Option<Vec<u8>>", "donor: &mut Option<PipelineRasterPages>")
    png=png.replace("OwnedFilter::new(donor", "PagedAdaptive::new(donor")
    png=png.replace("self.filled += report.output;", "self.filled += report.1;")
    png=png.replace("self.input_done = report.done;", "self.input_done = report.2;")
    png=png.replace("Ok((report.work, false))", "Ok((report.0, false))")
    harness=harness.replace("Some(rgba(width,height))", "Some(PipelineRasterPages::generated(width,height))")
    harness=harness.replace("Some(rgba(67,45))", "Some(PipelineRasterPages::generated(67,45))")
    pieces.extend([(root/"png-paged-adaptive.rs").read_text(), pages])
unit="\n".join(pieces+[error,png,harness])

def expected(width, height):
    value=0x65ab4522
    rgb=bytearray()
    for pos in range(width*height*4):
        value ^= (value<<13)&0xffffffff
        value ^= value>>17
        value ^= (value<<5)&0xffffffff
        rgb.append(255 if pos%4==3 else value&255)
    return bytes(rgb)

with tempfile.TemporaryDirectory(prefix="stream-png-zip-",dir=root/"🗑️generated") as directory:
    work=Path(directory)
    source_path=work/"pipeline.rs"
    source_path.write_text(unit)
    out=work/("pipeline.exe" if sys.platform=="win32" else "pipeline")
    cmd=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(source_path)]
    subprocess.run(cmd+["-O","-o",str(out)],check=True)
    subprocess.run([out, str(work)],check=True)
    subprocess.run(cmd+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"pipeline.rmeta")],check=True)
    for budget,chunk in [(17,7),(4096,4096)]:
        with zipfile.ZipFile(work/f"pack-{budget}-{chunk}.zip") as archive:
            assert archive.testzip() is None
            assert archive.namelist()==["page-1.png","page-2.png"]
            for number,width,height in [(1,281,37),(2,67,45)]:
                raw=archive.read(f"page-{number}.png")
                assert raw[:8]==b"\x89PNG\r\n\x1a\n"
                at=8
                n_idat=0
                compressed=bytearray()
                while at<len(raw):
                    length=struct.unpack_from(">I",raw,at)[0]
                    tag=raw[at+4:at+8]
                    body=raw[at+8:at+8+length]
                    assert struct.unpack_from(">I",raw,at+8+length)[0]==zlib.crc32(tag+body)
                    if tag==b"IDAT":
                        assert length+12<=4096
                        compressed.extend(body)
                        n_idat+=1
                    at+=length+12
                assert at==len(raw) and tag==b"IEND" and n_idat>=2
                assert len(zlib.decompress(compressed))==(width*4+1)*height
                image=fitz.Pixmap(raw)
                assert (image.width,image.height,image.n)==(width,height,4)
                assert image.samples==expected(width,height)
print(("Paged raster" if paged else "Flat raster") + ": two bounded PNG-to-ZIP pipelines matched every RGBA byte with MuPDF, and CRCs with zipfile/zlib")
