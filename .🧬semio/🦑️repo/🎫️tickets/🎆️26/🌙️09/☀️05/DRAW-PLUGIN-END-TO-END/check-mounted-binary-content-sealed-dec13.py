"""🖼️ Verify the archived frame conversion through staged private input admission."""
from base64 import b64encode
from hashlib import sha256
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import os
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import zlib

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
jpeg_receipts = True
jpeg_work = jpeg_receipts or "--jpeg-work" in sys.argv
jpeg_credit = jpeg_work or "--jpeg-credit" in sys.argv
workspace_credit = jpeg_credit or "--workspace-credit" in sys.argv
name = "wgpu-mounted-canvas-raster-exact-credit-dec13"
if jpeg_receipts:
    name = "wgpu-mounted-canvas-raster-content-discard-dec13"
elif jpeg_work:
    name = "wgpu-mounted-canvas-raster-jpeg-work-dec13"
elif jpeg_credit:
    name = "wgpu-mounted-canvas-raster-jpeg-credit-r2-dec13"
elif workspace_credit:
    name = "wgpu-mounted-canvas-raster-workspace-credit-r2-dec13"
jpeg_admitted = True
malformed_jpeg = "--malformed-jpeg" in sys.argv
fixture_jpeg = "--fixture-jpeg" in sys.argv or malformed_jpeg
malformed_stage = "--malformed-stage" in sys.argv
if fixture_jpeg and not malformed_stage:
    raise SystemExit("--fixture-jpeg requires --malformed-stage")
if malformed_stage:
    name = "wgpu-mounted-canvas-raster-malformed-dec13"
if jpeg_admitted:
    if malformed_stage or fixture_jpeg:
        raise SystemExit("--jpeg-admitted-stage is independent of diagnostic gates")
    centered = "--centered" in sys.argv or "--centered-progressive" in sys.argv
    if centered:
        name = "wgpu-mounted-canvas-raster-centered-dec13"
        expected = "8eedb7ceef6feacb50a9f2ea852defeb14803fd37f41f0454471cdb9841503a9"
    elif "--bounded" in sys.argv:
        name = "wgpu-mounted-canvas-raster-bounded-work-dec13"
        expected = "de820e29000a5ff0cd1bfe713012c88084e7d1cc5908ef6fa7a8ca7a650ff358"
    else:
        name = "wgpu-mounted-canvas-raster-binary-content-dec13"
        expected = "437290a7d7c4bf94c3b555b74b4f868df7aef66f8cb0539c09ba73f5c3cce458"
baseline = "--baseline" in sys.argv
selected = "wgpu-mounted-canvas-raster-request-lookup-r2-dec13" if baseline else name
if jpeg_admitted:
    assert sha256((generated/(name+".zip")).read_bytes()).hexdigest() == expected

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

def test_png(width, height, corrupt=False):
    signature = b"\x89PNG\r\n\x1a\n"
    header = chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    if corrupt:
        header = header[:-1] + bytes([header[-1] ^ 1])
    scanlines = (b"\x00" + b"\xff\x22\x11\xff" * width) * height
    return signature + header + chunk(b"IDAT", zlib.compress(scanlines)) + chunk(b"IEND", b"")

def png_url(data):
    return "data:image/png;base64," + b64encode(data).decode()

def checked_archive(stage, suffix):
    return ZipFile(generated / (stage + suffix))

with checked_archive(selected, ".zip") as z, checked_archive(name, "-final-dependencies-peer.zip") as capture:
    manifest = json.loads(z.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        paths = {p for p in (set(manifest["outputs"]) | set(guard["supplemental"])) if p.endswith(suffix)}
        path, = paths
        if path in manifest["outputs"]:
            expected = manifest["outputs"][path]
            data = z.read("tree/"+path)
        else:
            expected = guard["effective"][path]["sha256"]
            data = capture.read("peer/"+expected)
        assert sha256(data).hexdigest() == expected
        return path,data.decode()

    with TemporaryDirectory(prefix="frame-credit-", dir=generated) as work:
        work = Path(work)
        def native_file(name, body):
            path = work / name
            path.write_text(body)
            return path

        def test_port(suffix, filename):
            return native_file(filename, read(suffix)[1])

        staging_path, staging = read("📤️staging/🦀️.rs")
        def staging_path_replace(match):
            relative = match[1]
            if relative.startswith(("🧪️", "../🖼️")):
                return match[0]
            suffix = "📤️staging/" + relative
            _, module = read(suffix)
            if "raster-reservation-and-producer/" in relative:
                module = module.replace('    #[cfg(feature = "testkit")]\n    pub fn original_source','    pub fn original_source')
            return '#[path="'+native_file(f"staging-{staging_path_replace.serial}.rs",module).as_posix()+'"]'
        def sequential_staging_path_replace(match):
            staging_path_replace.serial += 1
            return staging_path_replace(match)
        staging_path_replace.serial = 0
        staging = re.sub(r'#\[path\s*=\s*"([^"]+)"\]',sequential_staging_path_replace,staging)
        staging_root = native_file("prepared.rs",staging)
        staged_prepared = work / "libsemio_ui_prepared.rlib"

        copy = (generated / "prepared-conversion-test.rsp").read_text()
        rsp = native_file("prepared.rsp",copy)
        rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
        subprocess.run([rustc,"--edition=2021","--crate-type=rlib","--crate-name=semio_ui_prepared",
                        "@"+str(rsp),str(staging_root),"-o",str(staged_prepared)],check=True)

        entry = (generated / "canvas-raster-conversion-real-test-entry.rs").read_text()
        entry = entry[:entry.index("/// 🧺 Owns bounded raster requests")]
        if jpeg_credit:
            jpeg = test_port("📸️jpeg/📥️decode/🦀️.rs", "jpeg.rs")
            entry = entry.replace(",jpeg_decoding,Orientation", ",Orientation")
            entry += '\n#[path="'+jpeg.as_posix()+'"] pub mod jpeg_decoding;\n'

        binary = read("🚪️io/🔢️binary/📥️source/🦀️.rs")[1]
        binary = re.sub(r'#\[cfg\(test\)\]\s*#\[path\s*=\s*"[^"]+"\]\s*mod tests;', "", binary)
        png = read("📷️png/📥️decode/🦀️.rs")[1]
        text = test_port("📷️png/📥️decode/📝️text/🦀️.rs","text.rs")
        png = png.replace('📝️text/🦀️.rs',text.as_posix())
        png = re.sub(r'#\[cfg\(test\)\]\s*#\[path\s*=\s*"[^"]+"\]\s*mod inflater_retirement_work_tests;', "", png)
        ports = {
            "mod binary_source;": native_file("binary.rs",binary),
            "mod png_decoding;": native_file("png.rs",png),
            "mod decode;": test_port("🖼️image/📥️decode/🦀️.rs","decode.rs"),
            "mod png_chunks_and_header;": test_port("🧱️png-chunks-and-header/🦀️.rs","png-chunks.rs"),
            "mod png_filters_and_samples;": test_port("🧮️png-filters-and-samples/🦀️.rs","png-samples.rs"),
        }
        for module, replacement in ports.items():
            entry,count = re.subn(r'(#\[path=")[^"]+("\]\s+(?:pub )?'+re.escape(module)+')',
                                  lambda m:m[1]+replacement.as_posix()+m[2],entry)
            assert count==1,module
        entry = entry.replace("pub use binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress};",
                               "pub use binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress,BinarySourceStorage,BinarySourceStorageRequest,BinarySourceError};")
        entry = entry.replace("RASTER_UPLOAD_BYTE_CAPACITY:usize=1024*1024","RASTER_UPLOAD_BYTE_CAPACITY:usize=16*1024*1024")
        entry += '\npub enum RasterUploadRefusal{Busy,Invalid(&\'static str)}\nfn queue_canvas_image_upload_sized(_:&str,_:&str,_:&str)->(Result<String,RasterUploadRefusal>,Option<(u32,u32)>){unreachable!()}\n'
        packet = read("🪣️packet-image-and-blend/🦀️.rs")[1]
        if jpeg_admitted:
            assert 'request.source.starts_with("data:image/jpeg;")' in packet and 'Some("image/jpeg")' in packet
        if fixture_jpeg:
            old = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else { None };'
            new = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else if request.source.starts_with("data:image/jpeg;") { Some("image/jpeg") } else { None };'
            assert packet.count(old) == 1
            packet = packet.replace(old, new)
        entry += packet[packet.index("const CANVAS_RASTER_LOOKUP_BUCKETS:"):packet.index("/// 🧺 Retains a request, decoder and paid finalizer")].replace("pub(super) fn ","fn ")
        begin = packet.index("/// 🧺 Retains a request, decoder and paid finalizer")
        boundary = packet.index("use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, ValueError};", begin)
        conversion = packet[begin:boundary]
        case = (ticket/"canvas-raster-exact-credit-test-dec13.rs").read_text()
        for key,data in {"SMALL":test_png(3,2), "LARGE":test_png(1024,512), "CORRUPT":test_png(1024,512,True)}.items():
            case = case.replace("{{"+key+"}}",png_url(data))
        if baseline:
            case = case.replace("owner.extent_claimed", "owner.initial_claimed")
        fixed = read("📊️credits-limits-and-fixed-lists/🦀️.rs")[1]
        i = fixed.rfind("#[derive(Debug)]",0,fixed.index("struct PreparedFixedPage"))
        j = fixed.index("    pub(super) fn close_backing_granted",i)
        fixed = fixed[i:j]+"}\n"
        input_source = read("📮️render-input-and-mailbox/🦀️.rs")[1]
        i = input_source.index("    pub fn try_push_raster_producer(")
        j = input_source.index("    pub fn try_push_eviction(",i)
        methods = input_source[i:j]
        metadata = '''
extern crate semio_ui_prepared as real_prepared;
mod semio_ui_prepared {
 pub use super::real_prepared::*;
 use std::mem::size_of;
 use semio_framework_value::{ValueError, RetainedCloneProgress};
 const PREPARED_RENDER_METADATA_ITEMS:usize=256;
 const PREPARED_RENDER_METADATA_PAGE_ITEMS:usize=32;
 const PREPARED_RENDER_METADATA_PAGES:usize=8;
'''+fixed+'''
 pub struct Limits { pub max_upload_items:usize }
 pub struct PreparedRenderInput { pub raster_producers:PreparedFixedList<PreparedRasterProducer>, pub uploads:Vec<()>, pub limits:Limits, pub preview_generation:u64, pub draw:crate::DrawList, pub overlay:Option<crate::DrawList> }
 impl PreparedRenderInput {
'''+methods+''' }
}
'''
        frame = packet[boundary:packet.index("pub fn draw_checkerboard",boundary)]
        frame += "\nimpl FrameCanvasRasterConversion {pub(crate) fn test_source_completed(&self)->Option<usize>{Some(self.conversion.as_ref()?.decoder.as_ref()?.original()?.progress().source_completed)}}\n"
        staged_draw = read("📋️draw-list-and-retained-output/🦀️.rs")[1]
        supp_types = staged_draw[staged_draw.index("/// 🧹 Tracks stable raster removal"):staged_draw.index("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct RasterKeepCursorV1")]
        supp_methods = staged_draw[staged_draw.index("    fn raster_suppression_turn("):staged_draw.index("    pub fn raster_keep_step<'a>")]
        mounted = read("🧺️mounted-canvas-rasters/🦀️.rs")[1].replace("//!", "//", 1)
        scaffold = (ticket/"mounted-raster-content-sequence-test-dec13.rs").read_text().replace("{{SMALL}}",png_url(test_png(3,2)))
        late_case = scaffold[scaffold.index("#[test]"):].replace("mounted_preserves_valid_before_and_after_content_discard", "mounted_rejects_bad_crc_without_losing_valid_neighbors").replace("data:image/webp;base64,AAAA", png_url(test_png(3,2,True)))
        if malformed_stage or jpeg_admitted:
            if not fixture_jpeg:
                scaffold += "\n" + late_case
        if fixture_jpeg or jpeg_admitted:
            oracle = json.loads((generated/"jpeg-canvas-oracle-dec13.json").read_text())
            row, = (r for r in oracle["rows"] if r["name"] == "baseline-color")
            jpeg = "data:image/jpeg;base64," + row["jpegBase64"]
            pixels = bytes(row["sharp"]["encoded"]["rgba"])
            if centered:
                fixtures = generated / "jpeg-idct-basis"
                varied = json.loads((fixtures / "varied.json").read_text())
                width = 33 if "--centered-progressive" in sys.argv else 31
                case, = (case for case in varied["cases"] if case["sub"] == "4:2:0" and case["w"] == width)
                jpeg_bytes = (fixtures / (case["name"] + ".jpg")).read_bytes()
                pixels = (fixtures / (case["name"] + ".rgba")).read_bytes()
                assert sha256(jpeg_bytes).hexdigest() == case["jpegSha"]
                assert sha256(pixels).hexdigest() == case["rgbaSha"]
                jpeg = "data:image/jpeg;base64," + b64encode(jpeg_bytes).decode()
            jpeg_case = late_case.replace("mounted_rejects_bad_crc_without_losing_valid_neighbors", "mounted_rejects_bad_crc_then_valid_jpeg")
            needle = 'requests.collect("surface","after","' + png_url(test_png(3,2)) + '")'
            assert jpeg_case.count(needle) == 1
            jpeg_case = jpeg_case.replace(needle, 'requests.collect("surface","after","' + jpeg + '")')
            rgba = ",".join(map(str,pixels))
            jpeg_case = jpeg_case.replace('while let Some(mut p)=i.raster_producers.pop(){assert_eq!(p.original_source().len(),24);', 'let mut jpeg_seen=false;while let Some(mut p)=i.raster_producers.pop(){if p.original_source().len()=='+str(len(pixels))+'{let expected:&[u8]=&['+rgba+'];assert!(p.original_source().iter().zip(expected).all(|(a,b)|a.abs_diff(*b)<=3));jpeg_seen=true}else{assert_eq!(p.original_source().len(),24);}')
            jpeg_case = jpeg_case.replace('i.raster_producers.release_backing_step();caller.retire(STOCK);', 'assert!(jpeg_seen);i.raster_producers.release_backing_step();caller.retire(STOCK);')
            broken, = (r for r in oracle["rows"] if r["name"] == "truncated")
            bad_jpeg = jpeg_case.replace(png_url(test_png(3,2,True)), "data:image/jpeg;base64," + broken["jpegBase64"])
            bad_jpeg = bad_jpeg.replace("mounted_rejects_bad_crc_then_valid_jpeg", "mounted_rejects_truncated_jpeg_then_valid_jpeg")
            if jpeg_admitted:
                scaffold += "\n" + jpeg_case + "\n" + bad_jpeg
            elif malformed_jpeg:
                scaffold += "\n" + bad_jpeg
            else:
                scaffold += "\n" + jpeg_case
        scaffold += "\n"+(ticket/"mounted-binary-content-sequence-test-dec13.rs").read_text().replace("{{SMALL}}",png_url(test_png(3,2)))
        entry += metadata+"\nmod conversion { use super::*;\n"+conversion+"\n"+frame+"\n}\n"+scaffold+supp_types+"\nimpl DrawList {\n"+supp_methods+"\n}\nmod mounted {\nuse crate::semio_ui_prepared;\n"+mounted+"\nimpl MountedCanvasRasters {pub(crate) fn test_discarding(&self)->bool{self.active.as_ref().is_some_and(|a|a.conversion.discarding_content())}pub(crate) fn test_source_completed(&self)->Option<usize>{self.active.as_ref()?.conversion.test_source_completed()}}\n}\n"

        entry_path = native_file("entry.rs",entry)
        final_rsp = native_file("case.rsp",copy+"--extern\nsemio_ui_prepared="+str(staged_prepared)+"\n-L\ndependency="+str(generated)+"\n")
        exe = work / ("check.exe" if os.name == "nt" else "check")
        config = ["--cfg", "exact_credit_baseline"] if baseline else (["--cfg", "workspace_credit"] if workspace_credit else [])
        if jpeg_work:
            config += ["--cfg", "jpeg_work"]
        if jpeg_receipts:
            config += ["--cfg", "jpeg_receipts"]
        subprocess.run([rustc,"--edition=2021","--test","-A","dead_code","@"+str(final_rsp),
                        *config,str(entry_path),"-o",str(exe)],check=True)
        subprocess.run([str(exe),"--nocapture","--test-threads=1"],check=True)
