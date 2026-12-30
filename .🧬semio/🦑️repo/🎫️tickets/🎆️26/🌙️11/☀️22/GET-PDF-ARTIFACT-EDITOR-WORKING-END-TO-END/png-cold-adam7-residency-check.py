from pathlib import Path
import subprocess,sys,tempfile
from PIL import Image

ticket=Path(__file__).parent
s=(ticket/"png-adam7-cold-mounted-check.py").read_text();scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")};exec(s[:s.index("assert sys.argv[1:]")],scope)
full=scope["setup"](True)
anchor="    let mut pixels = Vec::new();\n    pixels.try_reserve_exact(extent).map_err(|_| RasterError::Codec(\"PNG output buffer could not be allocated\".into()))?;"
probe="""    let queued = match &source.rows { PngScanlineSource::Queued(rows) => (rows.len(), rows.iter().map(Vec::len).sum::<usize>()), _ => (0,0) };
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(extent).map_err(|_| RasterError::Codec("PNG output buffer could not be allocated".into()))?;
    println!("{} {} {} {} {}", width, height, queued.0, queued.1, pixels.capacity());"""
assert full.count(anchor)==1
full=full.replace(anchor,probe)
main="""fn main(){let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read(&args[1]).unwrap();let image=decode_png_owned(source,4_194_304).unwrap();std::fs::write(&args[2],image.pixels).unwrap();}"""
full=full[:full.index("fn main(){")]+main
gen=ticket/"🗑️generated"
with tempfile.TemporaryDirectory(prefix="png-interlace-footprint-",dir=gen) as d:
 work=Path(d);rs=work/"probe.rs";rs.write_text(full);exe=work/("probe.exe" if sys.platform=="win32" else "probe")
 subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","-C","opt-level=1",str(rs),"-o",str(exe)],check=True)
 for name in ("adam7-37x33.png","adam7-1x1.png","ordinary-rgba.png"):
  png=gen/name;image=Image.open(png).convert("RGBA");out=work/"out.rgba"
  p=subprocess.run([str(exe),str(png),str(out)],capture_output=True,text=True,check=True);width,height,rows,queued,capacity=map(int,p.stdout.split())
  assert (width,height)==image.size and out.read_bytes()==image.tobytes() and capacity>=width*height*4
  assert (rows,queued)==((height,width*height*4) if png.read_bytes()[28] else (0,0))
  print(name,"dimensions",width,height,"resident_queued_rows",rows,"queued_rgba_bytes",queued,"final_rgba_capacity",capacity)
