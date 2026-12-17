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
jpeg_credit = True
workspace_credit = jpeg_credit or "--workspace-credit" in sys.argv
name = "wgpu-mounted-canvas-raster-exact-credit-dec13"
if jpeg_credit:
    name = "wgpu-mounted-canvas-raster-jpeg-credit-r2-dec13"
elif workspace_credit:
    name = "wgpu-mounted-canvas-raster-workspace-credit-r2-dec13"
baseline = "--baseline" in sys.argv
selected = "wgpu-mounted-canvas-raster-request-lookup-r2-dec13" if baseline else name

jpeg_metadata = "--jpeg-metadata" in sys.argv
jpeg_receipts = jpeg_metadata or "--jpeg-receipts" in sys.argv
if jpeg_receipts:
    name = "wgpu-mounted-canvas-raster-jpeg-metadata-dec13" if jpeg_metadata else "wgpu-mounted-canvas-raster-jpeg-receipts-dec13"
    selected = name
    jpeg_credit = True
    workspace_credit = True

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
                               "pub use binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress,BinarySourceStorage,BinarySourceStorageRequest};")
        entry = entry.replace("RASTER_UPLOAD_BYTE_CAPACITY:usize=1024*1024","RASTER_UPLOAD_BYTE_CAPACITY:usize=16*1024*1024")
        entry += '\npub enum RasterUploadRefusal{Busy,Invalid(&\'static str)}\nfn queue_canvas_image_upload_sized(_:&str,_:&str,_:&str)->(Result<String,RasterUploadRefusal>,Option<(u32,u32)>){unreachable!()}\n'
        packet = read("🪣️packet-image-and-blend/🦀️.rs")[1]
        entry += packet[packet.index("const CANVAS_RASTER_LOOKUP_BUCKETS:"):packet.index("/// 🧺 Retains a request, decoder and paid finalizer")].replace("pub(super) fn ","fn ")
        begin = packet.index("/// 🧺 Retains a request, decoder and paid finalizer")
        boundary = packet.index("use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, ValueError};", begin)
        conversion = packet[begin:boundary]
        if "--probe-jpeg-admission" in sys.argv:
            assert jpeg_receipts
            current = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else { None };'
            changed = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else if request.source.starts_with("data:image/jpeg;") { Some("image/jpeg") } else { None };'
            assert conversion.count(current) == 1
            conversion = conversion.replace(current, changed)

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
 pub struct PreparedRenderInput { pub raster_producers:PreparedFixedList<PreparedRasterProducer>, pub uploads:Vec<()>, pub limits:Limits, pub preview_generation:u64 }
 impl PreparedRenderInput {
'''+methods+''' }
}
'''
        frame = packet[boundary:packet.index("pub fn draw_checkerboard",boundary)]
        frame_case = (ticket/"frame-raster-exact-credit-test-dec13.rs").read_text()
        for key,data in {"SMALL":test_png(3,2), "LARGE":test_png(1024,512)}.items():
            frame_case = frame_case.replace("{{"+key+"}}",png_url(data))
        oracle = json.loads((generated/"jpeg-canvas-oracle-dec13.json").read_text())
        rows = {r["name"]:r for r in oracle["rows"]}
        extra = (ticket/"frame-raster-managed-jpeg-cases-dec13.rs").read_text()
        for key,value in {"JPEG":rows["baseline-color"]["jpegBase64"], "JPEG_TRUNCATED":rows["truncated"]["jpegBase64"], "RGBA":",".join(map(str,rows["baseline-color"]["sharp"]["encoded"]["rgba"])), "CORRUPT":png_url(test_png(3,2,True))}.items():
            extra = extra.replace("{{"+key+"}}",value)
        frame_case += "\n"+extra
        entry += metadata+"\nmod conversion { use super::*;\n"+conversion+"\n"+frame+"\nmod frame_tests {use super::*;\n"+frame_case+"\n}}"

        entry_path = native_file("entry.rs",entry)
        final_rsp = native_file("case.rsp",copy+"--extern\nsemio_ui_prepared="+str(staged_prepared)+"\n-L\ndependency="+str(generated)+"\n")
        exe = work / ("check.exe" if os.name == "nt" else "check")
        config = ["--cfg", "exact_credit_baseline"] if baseline else (["--cfg", "workspace_credit"] if workspace_credit else [])
        if jpeg_receipts:
            config += ["--cfg", "jpeg_receipts"]
        subprocess.run([rustc,"--edition=2021","--test","-A","dead_code","@"+str(final_rsp),
                        *config,str(entry_path),"-o",str(exe)],check=True)
        subprocess.run([str(exe),"--nocapture","--test-threads=1"],check=True)
