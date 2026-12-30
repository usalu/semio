/** 🖼️ Checks stream metadata from the mounted JPEG source against libvips. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const picker = execFileSync("rg", ["--files", "-g", "*jpeg-metadata.rs", "✏️s"], { encoding: "utf8" }).trim();
const orientation = "🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs";
const fixture = JSON.parse(readFileSync(join(picker, "..", "🧪️tests", "jpeg-orientation.json")));
const out = new URL("./🗑️generated/", import.meta.url);
mkdirSync(out, { recursive: true });
const outPath = fileURLToPath(out);
const probe = join(outPath, "jp-meta.rs");
const binary = join(outPath, process.platform === "win32" ? "jp-meta.exe" : "jp-meta");
const rustPath = path => JSON.stringify(resolve(path));
writeFileSync(probe, `
extern crate self as semio_framework_pixels_raster;
#[derive(Clone)]
pub struct RasterImage { width: u32, height: u32, pixels: Vec<u8> }
impl RasterImage { fn new(width: u32, height: u32) -> Self { Self { width, height, pixels: vec![0; width as usize * height as usize * 4] } } }
#[path = ${rustPath(orientation)}] mod orientation;
pub use orientation::*;
#[path = ${rustPath(picker)}] mod picker;
fn main() {
    let source = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let chunk: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    if std::env::args().nth(3).as_deref() == Some("tiff") {
        let mut reader = TiffOrientationReader::default();
        for page in source.chunks(chunk) { reader.advance(page); }
        let streamed = reader.advance(&[]);
        assert_eq!(streamed, tiff_orientation(&source));
        let code = (1..=8).find(|code| streamed.is_some() && Orientation::from_exif(*code) == streamed);
        println!("{}", code.unwrap_or(0));
        return;
    }
    if let Some(code) = std::env::args().nth(3).and_then(|code| code.parse().ok()) {
        use std::io::Write;
        let orientation = Orientation::from_exif(code).unwrap();
        let width: usize = std::env::args().nth(4).unwrap().parse().unwrap();
        let height: usize = std::env::args().nth(5).unwrap().parse().unwrap();
        let (upright_width, upright_height) = orientation.upright_size(width, height);
        let mut upright = Vec::new();
        for y in 0..upright_height {
            for x in 0..upright_width {
                let (sx, sy) = orientation.source_pixel(width, height, x, y).unwrap();
                upright.extend_from_slice(&source[(sy * width + sx) * 4..][..4]);
            }
        }
        assert!(orientation.source_pixel(width, height, upright_width, 0).is_none());
        assert!(orientation.source_pixel(width, height, 0, upright_height).is_none());
        let image = RasterImage { width: width as u32, height: height as u32, pixels: source };
        assert_eq!(apply_orientation(&image, orientation).pixels, upright);
        std::io::stdout().write_all(&upright).unwrap();
        return;
    }
    let mut parser = picker::JpegMetadata::new();
    for page in source[2..].chunks(chunk) {
        match parser.advance(page) {
            picker::Result::Image { width, height } => { println!("{width} {height}"); return; }
            picker::Result::More => {}
            picker::Result::Invalid => panic!("JPEG rejected"),
        }
    }
    panic!("JPEG metadata incomplete");
}
`);
execFileSync("rustc", ["--edition=2021", "-Awarnings", probe, "-o", binary], { stdio: "inherit" });
const pattern = Buffer.alloc(fixture.width * fixture.height * 3);
for (let y = 0; y < fixture.height; y++) {
  for (let x = 0; x < fixture.width; x++) {
    const at = (y * fixture.width + x) * 3;
    pattern[at] = x % 180;
    pattern[at + 1] = y % 140;
    pattern[at + 2] = (x + y) % 256;
  }
}
const plain = await sharp(pattern, { raw: { width: fixture.width, height: fixture.height, channels: 3 } }).jpeg().toBuffer();
const inputPixels = join(outPath, "jp-meta.rgba");
writeFileSync(inputPixels, await sharp(plain).ensureAlpha().raw().toBuffer());
for (const row of fixture.cases) {
  let jpeg = plain;
  if (row.orientation) {
    const tiff = Buffer.alloc(row.offset + 18);
    const bits = row.endian === "little" ? "LE" : "BE";
    const short = (value, at) => tiff[`writeUInt16${bits}`](value, at);
    const long = (value, at) => tiff[`writeUInt32${bits}`](value, at);
    tiff.write(row.endian === "little" ? "II" : "MM");
    short(42, 2);
    long(row.offset, 4);
    short(1, row.offset);
    short(0x0112, row.offset + 2);
    short(3, row.offset + 4);
    long(1, row.offset + 6);
    short(row.orientation, row.offset + 10);
    const marker = Buffer.from([255, 225, 0, 0]);
    marker.writeUInt16BE(tiff.length + 8, 2);
    jpeg = Buffer.concat([plain.subarray(0, 2), marker, Buffer.from("Exif\x00\x00"), tiff, plain.subarray(2)]);
  }
  const metadata = await sharp(jpeg).metadata();
  const upright = [metadata.autoOrient.width, metadata.autoOrient.height];
  assert.deepEqual(upright, row.upright, row.name);
  const uprightPixels = await sharp(jpeg).autoOrient().ensureAlpha().raw().toBuffer();
  const nativePixels = execFileSync(binary, [inputPixels, "1", String(row.orientation ?? 1), String(fixture.width), String(fixture.height)]);
  assert.deepEqual(nativePixels, uprightPixels, row.name);
  const input = join(outPath, "jp-meta.jpg");
  writeFileSync(input, jpeg);
  for (const page of fixture.pages) {
    const result = execFileSync(binary, [input, String(page)], { encoding: "utf8" }).trim().split(" ").map(Number);
    assert.deepEqual(result, upright, `${row.name}, reader page ${page}`);
  }
}
console.log(`${fixture.cases.length * fixture.pages.length} native JPEG stream dimensions and all nine upright pixel rasters agree with Sharp`);

const tiffVectors = JSON.parse(readFileSync("🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧪️tests/🧫️fixtures/🧭️orientation/🔣️.json")).tiff;
const tiffInput = join(outPath, "jp-meta.tiff");
for (const row of tiffVectors) {
  writeFileSync(tiffInput, Buffer.from(row.hex, "hex"));
  for (const page of fixture.pages) {
    const result = Number(execFileSync(binary, [tiffInput, String(page), "tiff"], { encoding: "utf8" }).trim());
    assert.equal(result, row.expected ?? 0, `${row.name}, reader page ${page}`);
  }
}
console.log(`${tiffVectors.length * fixture.pages.length} native TIFF stream vectors preserve the existing one-shot results`);
