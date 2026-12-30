from pathlib import Path
import json
import os
import re
import subprocess
import sys

ticket = Path(__file__).parent
root = Path(sys.argv[1])
paint = (root / "🎨️faithful-primitives/🦀️.rs").read_text()
affine = (root / "🎨️faithful-primitives/📐️affine/🦀️.rs").read_text()
reduce = (root / "🪆️reduce/🦀️.rs").read_text()
fixture = json.loads((ticket / "png-alpha-sampling.json").read_text())
placement = "\n".join(re.findall(r"^(?:pub\(super\) )?fn (?:source_over|image_affine|output_affine)[^\n]+|^pub\(super\) fn image_sample\b[\s\S]+?^\}|^const SAMPLE_OFFSETS:[^\n]+", paint, re.M))
transforms = "\n".join(re.findall(r"^pub (?:type Matrix|const IDENTITY|fn (?:compose|rotation|inverse_linear|unmap)\()[^\n]+", affine, re.M))
reduction = "\n".join(re.findall(r"^pub\(super\) fn reduced_pixel\b[\s\S]+?^\}|^const SAMPLES_PER_SIDE:[^\n]+", reduce, re.M))
cases = ",".join(f'("{c["id"]}",{c["rgba"]},{c["expected"]},{c["reduced"]})' for c in fixture["cases"])
sw, sh, width, height = (fixture[key] for key in ("sourceWidth", "sourceHeight", "width", "height"))
x, y = fixture["probe"]
background = fixture["background"]
source = """
type Vec2 = [f64;2];
struct Pixels([[u8;4];2]);
impl Pixels {
    fn pixel(&self, index: usize) -> Option<[u8;4]> { self.0.get(index).copied() }
}
struct Raster { width:u32, height:u32, rgba:Pixels }
#[allow(dead_code)]
enum PdfItem {
    Image { x:f64,y:f64,width:f64,height:f64,rotation:f64,affine:Option<[f64;6]>,card:Option<usize>,raster:Option<Raster> },
    Other,
}
mod affine { use super::Vec2;
""" + transforms + "\n}\n" + placement + "\n" + reduction + f"""
fn main() {{
    for (name, pixels, expected, reduced) in [{cases}] {{
        assert_eq!(reduced_pixel(|i| pixels.get(i).copied(), ({sw},{sh}),(1,1),0,0),Some(reduced),"{{name}} reduction");
        for rotation in [0.0, std::f64::consts::FRAC_PI_2] {{
            let image = PdfItem::Image {{
                x:0.0,y:0.0,width:{width}.0,height:{height}.0,rotation,affine:None,card:None,
                raster:Some(Raster{{width:{sw},height:{sh},rgba:Pixels(pixels)}}),
            }};
            let mut observed = {background};
            source_over(&mut observed,image_sample(&image,1.0,[{x}.0,{y}.0,1.0,1.0]));
            for channel in 0..4 {{
                assert!(observed[channel].abs_diff(expected[channel]) <= {fixture["tolerance"]}, "{{name}} {{rotation}} {{observed:?}}");
            }}
            println!("{{name}} at {{rotation:.2}} radians: {{observed:?}}");
        }}
    }}
}}
"""
source = source.replace("pub(super) ", "")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / ("png-alpha-probe.exe" if os.name == "nt" else "png-alpha-probe")
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", str(binary), "-"], input=source, text=True, check=True)
try:
    subprocess.run([str(binary.resolve())], check=True)
finally:
    binary.unlink(missing_ok=True)
