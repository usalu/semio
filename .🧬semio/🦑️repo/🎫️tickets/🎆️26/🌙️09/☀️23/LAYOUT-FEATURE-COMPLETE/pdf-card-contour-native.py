"""🧵️ Compiles the actual card PDF and SVG segment serializers into a neutral contour witness."""
from pathlib import Path
import json
import subprocess
import sys

source, fixture, output = map(Path, sys.argv[1:])
law = json.loads(fixture.read_text())
text = source.read_text()
begin = text.index("fn pdf_segment(")
end = text.index("/// ✂️ PDF piece", begin)
segment = text[begin:end]
state_start = text.find("pub struct PdfCardPathCursor")
if state_start != -1:
    state_start = text.rfind("///", 0, state_start)
    segment = text[state_start:end]
svg_start = text.index("pub fn svg_step")
svg = text[svg_start:text.index("fn svg_paint(",svg_start)]
new = state_start != -1
arg = ", &mut cursor" if new else ""
state = "let mut cursor = PdfCardPathCursor::default();" if new else ""
segments = [
    "CardSegment::Move { to: law_move }",
    "CardSegment::Line { to: law_line }",
    "CardSegment::Close",
    "CardSegment::Quad { ctrl: law_control, to: law_end }",
]
variables = "\n".join(f"let law_{key} = [{x}.0,{y}.0];" for key in ("move","line","control","end") for x,y in [law[key]])
wrapper = f"""
type CardPoint = [f64;2];
#[derive(Clone, Copy)]
enum CardSegment {{ Move {{to:CardPoint}}, Line {{to:CardPoint}}, Quad {{ctrl:CardPoint,to:CardPoint}}, Cubic {{ctrl1:CardPoint,ctrl2:CardPoint,to:CardPoint}}, Close }}
impl CardSegment {{
    fn points(self)->impl Iterator<Item=CardPoint>{{
        let points=match self {{
            Self::Move{{to}} | Self::Line{{to}} => [Some(to),None,None],
            Self::Quad{{ctrl,to}} => [Some(ctrl),Some(to),None],
            Self::Cubic{{ctrl1,ctrl2,to}} => [Some(ctrl1),Some(ctrl2),Some(to)],
            Self::Close=>[None,None,None],
        }};
        points.into_iter().flatten()
    }}
}}
{segment}
{svg}
fn main() {{
    let output=std::env::args_os().nth(1).unwrap();
    let output=std::path::Path::new(&output);
    {variables}
    let segments=[{",".join(segments)}];
    {state}
    let pdf:String=(0..segments.len()).map(|index|pdf_segment(&segments,index,|point|point{arg})).collect();
    let svg:String=segments.iter().map(svg_step).collect();
    std::fs::write(output.join("production-ops.txt"),pdf).unwrap();
    std::fs::write(output.join("production-d.txt"),svg).unwrap();
}}
"""
output.mkdir(parents=True,exist_ok=True)
program=output/"card-contour.rs"
binary=output/"card-contour"
program.write_text(wrapper)
subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(program),"-o",str(binary)],check=True)
subprocess.run([str(binary.resolve()),str(output)],check=True)
