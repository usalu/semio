# 🧭️ Compare the actual WebP EXIF reader and orientation mapper with the Sharp fixture.
import base64
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
pixels = root / "🧰️framework/🔨️modules/🔲️pixels"
webp = (pixels / "🕸️webp/📥️decode/🦀️.rs").read_text()
parser = webp[webp.index("fn chunk("):webp.index("/// 🧵️ One WebP decode")]
orientation = (pixels / "🖼️image/🧭️orientation/🦀️.rs").read_text()
orientation = orientation[orientation.index("#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]"):orientation.index("/// ⏮️ The orientation an encoded JPEG")]
editor = root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
source = (editor / "🎞️reserved-import/🪜️base64/🦀️.rs").read_text()
mapper_start = source.index("fn oriented_extent(")
mapper = source[mapper_start:source.index("\nuse semio_s_artifact", mapper_start)]
fixture = json.loads((editor / "🎮️commands/📥️import-png/🧪️tests/extended-formats.json").read_text())
walk_start = webp.index(" fn walk(")
walk_end = webp.index(" fn alpha_start(", walk_start)
walker = """
#[derive(Debug, PartialEq, Eq)]
enum DecodeError { Invalid, Truncated, Animated }
const INVALID: DecodeError = DecodeError::Invalid;
const TRUNCATED: DecodeError = DecodeError::Truncated;
const ANIMATED: DecodeError = DecodeError::Animated;
struct Input { data: Vec<u8> }
#[derive(Default)]
struct Lossless { range: Option<(usize, usize)> }
impl Lossless {
    fn begin(&mut self, start: usize, end: usize) { self.range = Some((start, end)); }
}
struct Walker {
    input: Input,
    at: usize,
    chunks: usize,
    alpha: usize,
    alpha_end: usize,
    stream: usize,
    stream_end: usize,
    phase: &'static str,
    lossless: Lossless,
}
impl Walker {
    fn new(data: Vec<u8>) -> Self {
        Self { input: Input { data }, at: 12, chunks: 0, alpha: 0, alpha_end: 0,
            stream: 0, stream_end: 0, phase: "chunks", lossless: Lossless::default() }
    }
"""
program = orientation + "\nconst MAXIMUM_CHUNKS:usize=4096;\n" + parser
program += walker + webp[walk_start:walk_end] + "}\n"
program += "\nstruct RasterImage{width:u32,height:u32,pixels:Vec<u8>}\n" + mapper + "\nfn main(){\n"
for number in (2, 6):
    row = next(case for case in fixture["cases"] if case["name"] == f"webp-lossless-orientation-{number}")
    data = ",".join(map(str, base64.b64decode(row["base64"])))
    expected = ",".join(map(str, row["rgba"]))
    program += f"""
let data = vec![{data}];
let orientation = exif_orientation_block(&data).and_then(tiff_orientation).unwrap_or_default();
assert_eq!(orientation, Orientation::from_exif({number}).unwrap());
let source = RasterImage {{ width: 3, height: 2, pixels: vec![255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255,0,255,255,255,255,0,255,255] }};
assert_eq!(oriented_extent(3, 2, orientation), ({row["width"]}, {row["height"]}));
let mut pixels = Vec::new();
for _ in 0..6 {{ orient_pixels(&source, orientation, &mut pixels, 1); }}
assert_eq!(pixels, vec![{expected}]);
"""
program += r"""
let mut exif_offset = 12;
loop {
    let (kind, start, end) = chunk(&data, exif_offset).unwrap();
    if kind == *b"EXIF" { break; }
    exif_offset = end + (end - start) % 2;
}
let mut short_riff = data.clone();
short_riff[4..8].copy_from_slice(&((exif_offset - 8) as u32).to_le_bytes());
assert!(exif_orientation_block(&short_riff).is_none());
let mut too_long = data.clone();
too_long[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
assert!(exif_orientation_block(&too_long).is_none());
assert!(chunk(b"JUNK\x01\x00\x00\x00\xff", 0).is_none());
assert_eq!(chunk(b"JUNK\x01\x00\x00\x00\xff\x00", 0), Some((*b"JUNK", 8, 9)));

let mut valid = Walker::new(data.clone());
while valid.phase == "chunks" { valid.walk().unwrap(); }
assert_eq!(valid.phase, "lossless");
let (start, end) = valid.lossless.range.unwrap();
assert!(start < end && end <= data.len());
let mut header_only = data;
header_only[4..8].copy_from_slice(&4u32.to_le_bytes());
let mut bounded = Walker::new(header_only);
assert_eq!(bounded.walk(), Err(TRUNCATED));
assert!(bounded.lossless.range.is_none());
println!("WebP orientation agrees and RIFF bounds contain frame and EXIF reads");
}
"""

(Path(__file__).parent/"🗑️generated/webp-orientation-audit.rs").write_text(program)
