from pathlib import Path
import json, re, sqlite3, subprocess, sys, tempfile

ticket=Path(__file__).parent
export=(Path(sys.argv[1])/"📤️export/🦀️.rs").read_text()
draft=export[export.index("enum PendingPageImage"):export.index("/// 📸️ A PNG export of one retained snapshot")]
failure=re.search(r"^    fn fail_raster\([\s\S]+?^    \}",export,re.M)[0]
cases=json.loads((ticket/"png-draft-image-sequence-cases.json").read_text())
with sqlite3.connect(":memory:") as sql:
    for case in cases:
        (expected,failed)=sql.execute("SELECT CASE WHEN NOT ?1 THEN \x27complete\x27 WHEN NOT ?2 THEN \x27geometry,refused\x27 ELSE \x27geometry,decoded,painted-part,complete\x27 END, ?1 AND NOT ?2", (case["visible"],case["png"])).fetchone()
        assert expected==",".join(case["turns"]) and bool(failed)==case["failed"]
shim=r"""
use std::sync::Arc;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum PageRasterError { ImageUnsupported }
type Fault = &\x27static str;
fn png_export_raster_fault(_:PageRasterError)->Fault{"visible-image-unsupported"}
struct ImageLayer{visible:bool,png:bool}
struct PaintedObject{layers:Vec<ImageLayer>}
struct PageRaster;
struct PageImageGeometry;
struct PageImagePaint { remaining:usize }
const PNG_IMAGE_STEP_CELLS:usize=16_384;
impl PageRaster {
    fn prepare_export_layer(&mut self,layer:&ImageLayer)->Result<(usize,Option<PageImageGeometry>),PageRasterError>{
        Ok((0,layer.visible.then_some(PageImageGeometry)))
    }
    fn decode_png_layer(layer:&ImageLayer)->Result<(),PageRasterError>{
        if layer.png{Ok(())}else{Err(PageRasterError::ImageUnsupported)}
    }
}
impl PageImageGeometry { fn with_image(self,_:())->PageImagePaint { PageImagePaint {remaining:2} } }
impl PageImagePaint {
    fn advance(&mut self,_:&mut PageRaster,_:usize)->(usize,bool){ self.remaining-=1;(1,self.remaining==0) }
}
struct PngExport { failure:Option<PageRasterError>, draft:Option<PageDraft>, color:Option<()>, effects:Vec<()>, bundle:Option<()> }
impl PngExport { FAILURE }
fn sequence(visible:bool,png:bool)->(Vec<&\x27static str>,bool){
    let draft=PageDraft{raster:PageRaster,objects:Arc::new(vec![PaintedObject{layers:vec![ImageLayer{visible,png}]}]),object:0,layer:0,image:None};
    let mut work=PngExport{failure:None,draft:Some(draft),color:None,effects:vec![()],bundle:Some(())};
    let mut result=Vec::new();
    for _ in 0..5 {
        let draft=work.draft.as_mut().unwrap();
        match draft.draw(4) {
            Ok(true)=>{result.push("complete");return (result,false)},
            Ok(false)=>{
                result.push(match draft.image.as_ref().unwrap(){
                    PendingPageImage::Decode(_)=>"geometry",
                    PendingPageImage::Paint(image) if image.remaining==2=>"decoded",
                    PendingPageImage::Paint(_)=>"painted-part",
                });
                assert!(work.bundle.is_some());
            },
            Err(error)=>{
                assert_eq!(work.fail_raster(error),"visible-image-unsupported");
                assert!(work.draft.is_none()&&work.color.is_none()&&work.effects.is_empty()&&work.bundle.is_none());
                assert_eq!(work.failure,Some(PageRasterError::ImageUnsupported));
                result.push("refused");return (result,true);
            },
        }
    }
    panic!("dispatched too many turns");
}
fn main(){ROWS}
""".replace(r"\x27",chr(39)).replace("FAILURE",failure)
cases_rs=[]
for case in cases:
    expected="vec!"+json.dumps(case["turns"])
    cases_rs.append(f"assert_eq!(sequence({str(case['visible']).lower()},{str(case['png']).lower()}),({expected},{str(case['failed']).lower()}));")
with tempfile.TemporaryDirectory(prefix="png-draft-image-sequence-",dir=ticket/"🗑️generated") as directory:
    work=Path(directory); src=work/"test.rs"; src.write_text(draft+shim.replace("ROWS","\n".join(cases_rs)))
    cmd=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(src),"-Awarnings"]
    native=work/("test.exe" if sys.platform=="win32" else "test")
    subprocess.run(cmd+["-o",str(native)],check=True); subprocess.run([str(native)],check=True)
    subprocess.run(cmd+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"test.rmeta")],check=True)
print("Mounted image draw and failure sequence agrees with independent neutral cases for visible PNG, refused JPEG and off-raster layer")
