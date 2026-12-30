from pathlib import Path
import json
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
stage = ticket / "🗑️generated/image-export-scope"
context = {"__file__": str(ticket / "image-export-scope-proof.py")}
parent = Path(context["__file__"]).read_text()
exec(parent[:parent.index("with tempfile.TemporaryDirectory")], context)

def text_piece(detail, start, end):
    return context["section"](detail, start, end)

geometry = context["shim"].split("fn run(collides:", 1)[0].replace(
    "enum ObjectKind { Image, Form }", "enum ObjectKind { Image, Form, Text }"
).replace("    Other,", "    Other,\n    Text(&'static str),").replace(
    "                PdfOp::Other => return None,", "                PdfOp::Other => return None,"
).replace(
    "            PdfOp::Other => return None,", "            PdfOp::Text(value) => (ObjectKind::Text, (*value).into()),\n            PdfOp::Other => return None,"
)
main=r'''
struct Layers;
impl Layers {
    fn hidden_operators(&self, _: &dyn PdfProgram) {}
    fn hides(&self, _: &PdfSnapshot, _: &PdfPage, _: &PageObject, _: &()) -> bool { false }
}
fn inline() -> PdfOp { PdfOp::InlineImage{image:Box::new(sample("",1,1,[0,0,255,255]))} }
fn cycle() -> PdfSnapshot {
    PdfSnapshot {
        pages: vec![PdfPage{content:vec![draw("A"), draw("A"), draw("missing")]}],
        forms: vec![
            PdfFormXObject{id:"A".into(),content:vec![PdfOp::Text("A"),inline(),draw("B")]},
            PdfFormXObject{id:"B".into(),content:vec![PdfOp::Text("B"),inline(),draw("A")]},
        ],
        images: vec![], objects: vec![],
    }
}
fn depth() -> PdfSnapshot {
    PdfSnapshot {
        pages: vec![PdfPage{content:vec![draw("0")]}],
        forms: (0..27).map(|i|PdfFormXObject{id:i.to_string(),content:vec![PdfOp::Text("D"),inline(),draw(&(i+1).to_string())]}).collect(),
        images: vec![], objects: vec![],
    }
}
fn main(){
    for model in [cycle(),depth()] {
        let mut reads=String::new();
        visit_page_texts(&model,0,&model.pages[0],&mut FontMeasurements::new(&model),None,|object| {
            reads.push_str(&object.text);
            Ok::<(),()>(())
        }).unwrap();
        let mut export=ImageExport::new(&model,&[],false).archived();
        while !export.step(&model) {}
        println!("{reads} {}",export.take_archive().unwrap().unwrap().files.len());
    }
}
'''
try:
    after_path = Path(sys.argv[1]) / "📤️export/🦀️.rs" if "--live" in sys.argv else stage / "acyclic-export.staged.rs"
    preview = (stage / "image-preview.staged.rs").read_text()
    with tempfile.TemporaryDirectory(prefix="cycles-",dir=stage) as directory:
        work = Path(directory)
        outputs = {}
        for file in [stage / "acyclic-export.before.rs", after_path]:
            detail=file.read_text()
            guard=text_piece(detail,"/// 🔁️ Tracks form references","/// 🔤️ Reads page and form text") if "struct ExportFormPath" in detail else ""
            texts=text_piece(detail,"/// 🔤️ Reads page and form text","fn page_texts")
            images=text_piece(detail,"struct ImageExportEntry","/// 🗣️ Whether an export command")
            source=work/"probe.rs"
            source.write_text(geometry+context["pixels"]+text_piece(preview,"pub fn image_download(","/// 🛰️")+guard+texts+images+main)
            native=work/"probe.exe"
            subprocess.run(context["compiler"]+[str(source),"-o",str(native)],check=True,timeout=60)
            output=subprocess.check_output([str(native)],text=True,timeout=20)
            outputs[file]=output.splitlines()
            if "--wasi" in sys.argv:
                component=work/"probe.wasm"
                subprocess.run(context["compiler"]+[str(source),"--target","wasm32-wasip2","-o",str(component)],check=True,timeout=60)
                wasi=subprocess.check_output(["node",context["runner"],"run",str(component),"--jco-dir",str(work/("jco-"+str(len(outputs))))],text=True,timeout=90)
                assert wasi == output
        before, after = outputs.values()
        assert before == ["AB"*24+" 48", "D"*24+" 24"], before
        assert after == ["ABAB 4", "D"*24+" 24"], after
        print(json.dumps({"cycleBefore":48,"cycleAfter":4,"legitimateDepth":24,"native":True,"WASI":"--wasi" in sys.argv,"live":"--live" in sys.argv}))
except subprocess.CalledProcessError:
    raise
