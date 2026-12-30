from pathlib import Path
import base64, json, subprocess, sys, tempfile, xml.etree.ElementTree as ET
import fitz
from PIL import Image

ticket=Path(__file__).parent
text=(Path(sys.argv[1])/"📤️export/🦀️.rs").read_text()
old=(ticket/"svg-image-entry-original.rs").read_text().strip()
candidate=(ticket/"svg-image-entry-bounded.rs").read_text().strip()
mounted="--mounted" in sys.argv
assert (candidate if mounted else old) in text
buf=text[text.index("#[derive(Default)]\nstruct SvgBuffer"):text.index("fn svg_stroke_dash(") if "fn svg_stroke_dash(" in text else text.index("/// 🫥️ The visible words of page")]
escaped=text[text.index("struct EscapedSvgText"):text.index("fn number(")]
driver=(ticket/"svg-overlay-bounded-driver.rs").read_text().split("struct PageObject",1)[0]
shim=r"""
struct Geometry { width: f64,height:f64 }
impl std::ops::Index<&str> for Geometry {
    type Output=f64;
    fn index(&self,key:&str)->&f64{ if key=="width" {&self.width} else {&self.height} }
}
fn number(value:&f64)->f64{*value}
fn prechange(source:&str,layer:&Geometry,transform:&str,opacity:&str)->String{OLD}
fn bound(source:&str,layer:&Geometry,transform:&str,opacity:&str,maximum:usize)->Result<String,Fault>{
    use std::fmt::Write;
    Ok({NEW})
}
fn main(){
    let source=std::env::args().nth(1).unwrap();
    let geometry=Geometry{width:8.0,height:6.0};
    let baseline=prechange(&source,&geometry,"","");
    let actual=bound(&source,&geometry,"","",baseline.len()).unwrap();
    assert_eq!(baseline,actual);
    assert_eq!(bound(&source,&geometry,"","",baseline.len()-1).unwrap_err(),"svg-export-limit");
    let broad="a".repeat(512*1024);
    COUNT.store(0,Relaxed); WATCH.store(256*1024,Relaxed);
    let rejected=bound(&broad,&geometry,"","",256);
    WATCH.store(0,Relaxed);
    assert_eq!(rejected.unwrap_err(),"svg-export-limit");
    assert_eq!(COUNT.load(Relaxed),0);
    assert_eq!(bound("x<y&z",&geometry," transform=\"scale(1)\""," opacity=\"0.75\"",512).unwrap(),
        prechange("x<y&z",&geometry," transform=\"scale(1)\""," opacity=\"0.75\""));
    print!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"6\">{actual}</svg>");
}
""".replace("OLD",old).replace("NEW",candidate)
with tempfile.TemporaryDirectory(prefix="svg-image-bound-",dir=ticket/"🗑️generated") as directory:
    root=Path(directory); rs=root/"probe.rs"; rs.write_text(driver+buf+escaped+shim)
    png=root/"fixture.png"
    image=Image.new("RGB",(8,6),(71,178,42)); image.save(png)
    data="data:image/png;base64,"+base64.b64encode(png.read_bytes()).decode()
    native=root/("probe.exe" if sys.platform=="win32" else "probe")
    command=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(rs)]
    subprocess.run(command+["-o",str(native)],check=True)
    svg=subprocess.check_output([str(native),data],text=True)
    if "--wasi" in sys.argv:
        wasi_source=root/"embed.rs"
        old_argument="let source=std::env::args().nth(1).unwrap();"
        wasi_source.write_text(rs.read_text().replace(old_argument,"let source=String::from("+json.dumps(data)+");"))
        component=root/"probe.wasm"
        runner=Path("node_modules/@bytecodealliance/jco/dist/jco.js")
        assert runner.is_file()
        generated=root/"jco"; generated.mkdir()
        subprocess.run(command[:6]+[str(wasi_source),"--target","wasm32-wasip2","-o",str(component)],check=True,timeout=60)
        actual=subprocess.check_output(["node",str(runner),"run",str(component),"--jco-dir",str(generated)],text=True,timeout=90)
        assert actual==svg
    element,=ET.fromstring(svg)
    assert element.attrib["href"]==data and element.attrib["width"]=="8" and element.attrib["height"]=="6"
    with fitz.open(stream=svg.encode(),filetype="svg") as rendered:
        pix=rendered[0].get_pixmap(alpha=False)
        assert pix.pixel(pix.width//2,pix.height//2)==(71,178,42),pix.pixel(pix.width//2,pix.height//2)
    subprocess.run(command+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(root/"probe.rmeta")],check=True)
print(json.dumps({"mode":"mounted" if mounted else "candidate","actualWasi":"--wasi" in sys.argv,"fixturePixels":48,"exactSvg":True,"oneShort":"svg-export-limit","largeRefusalAllocations":0,"independent":["Pillow","MuPDF","ElementTree"]}))
