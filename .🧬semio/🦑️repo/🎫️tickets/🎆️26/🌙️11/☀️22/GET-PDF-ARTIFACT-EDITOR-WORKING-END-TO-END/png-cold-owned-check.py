from pathlib import Path
import base64, json, random, re, subprocess, sys, tempfile
from PIL import Image
import fitz

ticket=Path(__file__).parent
root=Path.cwd()/"🧰️framework/🔨️modules"
pixels=root/"🔲️pixels"
deflate=root/"🗜️deflate"
core=pixels/"📤️png-encoding-core/🦀️.rs"
baseline=(ticket/"png-cold-decode-baseline.rs").read_text()
candidate=(ticket/"png-cold-owned-candidate.rs").read_text()
actual=core.read_text()
mounted="--mounted" in sys.argv
page=Path(sys.argv[sys.argv.index("--page")+1]) if "--page" in sys.argv else None

def extract(source, start):
    first=source.index(start)
    opening=source.index("{",first)
    depth=0
    for end in range(opening,len(source)):
        depth+=int(source[end]=="{")-int(source[end]=="}")
        if depth==0: return source[first:end+1]
    raise AssertionError(start)
if mounted:
    assert "pub fn decode_png_owned(data: Vec<u8>, maximum_pixels: usize)" in actual
    assert "PngScanlineDecoder::from_vec_with_pixel_limit(data, maximum_pixels)" in actual
else:
    assert baseline in actual
    actual=actual.replace(baseline,candidate)

def link(path, name, use=True):
    visibility=f" use {name}::*;" if use else ""
    return f"#[path={json.dumps(str(path),ensure_ascii=False)}] mod {name};{visibility}"

with tempfile.TemporaryDirectory(prefix="png-cold-owned-",dir=ticket/"🗑️generated") as directory:
    work=Path(directory)
    codec=work/"codec.rs"; codec.write_text(actual)
    chunks=work/"chunks.rs"; chunks.write_text((pixels/"🧱️png-chunks-and-header/🦀️.rs").read_text().replace("#[derive(semio_framework_value::RetireOwned)]",""))
    paths=[link(deflate/folder/"🦀️.rs",name) for folder,name in [("📋️errors-and-tables","errors_and_tables"),("🔁️bit-io-and-huffman","bit_io_and_huffman"),("🧱️inflate-state","inflate_state"),("🚰️inflater","inflater")]]
    paths += [link(pixels/"🗜️deflate/🦀️.rs","deflate",False),link(chunks,"png_chunks_and_header"),link(pixels/"🧮️png-filters-and-samples/🦀️.rs","png_filters_and_samples"),link(pixels/"🔄️scanline-decoder/🦀️.rs","scanline_decoder"),link(codec,"png_encoding_core")]
    parent=(pixels/"🦀️.rs").read_text()
    crc=parent[parent.index("fn crc32(data:"):parent.index("//#endregion Crc32")]
    driver=(ticket/"png-cold-owned-driver.rs").read_text().replace("PATHS","\n".join(paths)).replace("\nCRC\n","\n"+crc+"\n").replace("BASELINE",baseline[baseline.index("pub fn decode_png"):])
    if mounted:
        driver=driver.replace("decode_png_owned(duplicate)", "decode_png_owned(duplicate, 4_194_304)").replace("decode_png_owned(invalid.clone())", "decode_png_owned(invalid.clone(), 4_194_304)").replace("decode_png_owned(inputs)", "decode_png_owned(inputs, 4_194_304)")
    page_function = ""
    page_tests = ""
    if page:
        picture=(page/"🖼️page-picture/🦀️.rs").read_text()
        b64=(root/"🚪️io/🔤️base64/🦀️.rs").read_text()
        source=extract(picture,"fn image_source(")
        assert ("decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize)" if mounted else "decode_png_owned(data)") in source and "maximum.div_ceil(3)" in source
        page_function = "\n".join(["extern crate self as semio_framework_io_base64;", "extern crate self as semio_framework_pixels;", "const PICTURE_SOURCE_PIXELS: u64 = 4 * 1024 * 1024;", extract(b64,"pub enum Base64Error"), *(extract(b64,n) for n in ("fn sextet(","pub fn decode_standard_quad(","fn decode_bytes(","pub fn base64_standard_decode(")), source])
        page_tests = """
        let [valid, signature, zero, oversized]:[std::ffi::OsString;4]=args.collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(image_source(&std::fs::read_to_string(valid).unwrap()),Some(new));
        for invalid in [signature,zero,oversized] {
            assert!(image_source(&std::fs::read_to_string(invalid).unwrap()).is_none());
        }
        """
    driver=driver.replace("PAGE_FUNCTION",page_function).replace("PAGE_TESTS",page_tests)
    rust=work/"main.rs"; rust.write_text(driver)
    command=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(rust)]
    executable=work/("probe.exe" if sys.platform=="win32" else "probe")
    subprocess.run(command+["-C","opt-level=2","-o",str(executable)],check=True)
    subprocess.run(command+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"probe.rmeta")],check=True)
    w,h=257,259
    generator=random.Random(8261)
    fixture=work/"noise.png"
    image=Image.frombytes("RGB",(w,h),generator.randbytes(w*h*3)); image.save(fixture)
    rgba=work/"result.rgba"
    more=[]
    if page:
        original=fixture.read_bytes()
        bad_signature = b"!" + original[1:]
        zero_width = original[:16] + bytes(4) + original[20:]
        too_many_pixels = original[:16] + (4_194_305).to_bytes(4,"big") + original[20:]
        for index, variant in enumerate([original,bad_signature,zero_width,too_many_pixels]):
            encoded=work/f"image-{index}.b64"
            encoded.write_bytes(base64.b64encode(variant))
            more.append(str(encoded))
    outcome=subprocess.check_output([str(executable),str(fixture),str(rgba),"refuse",*more],text=True).split()
    assert list(map(int,outcome))==[1,0,w,h,w*h*4],outcome
    expected=image.convert("RGBA").tobytes()
    assert rgba.read_bytes()==expected
    assert fitz.Pixmap(str(fixture)).samples==image.tobytes()
    print(json.dumps({"mode":"mounted" if mounted else "candidate","compressedBytes":fixture.stat().st_size,"rgbaBytes":len(expected),"compressedCopyAllocations":[1,0],"rgbaRefusal":"error","pageImageCases":4 if page else 0,"independent":["Pillow","MuPDF"]}))
