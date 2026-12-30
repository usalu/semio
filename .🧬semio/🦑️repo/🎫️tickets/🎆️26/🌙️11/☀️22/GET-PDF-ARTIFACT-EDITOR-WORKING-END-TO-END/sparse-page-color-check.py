from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page = Path(sys.argv[1])
raster = (page/"🖼️page-picture/🦀️.rs").read_text()
blend = re.search(r"^impl BlendSpan \{[\s\S]+?^\}", raster, re.M)[0]
assert blend.count("picture.pixels[y * picture.width + x]") == 1
sparse = (blend.replace("impl BlendSpan", "impl SparseBlendSpan")
          .replace("picture: &mut Picture", "picture: &mut SparsePicture")
          .replace(") -> (usize, bool) {", ") -> Result<(usize, bool), CanvasError> {")
          .replace("picture.pixels[y * picture.width + x]", "picture.pixels.color_mut(y * picture.width + x, usize::MAX)?")
          .replace("(end - start, end == mask.values.len())","Ok((end - start, end == mask.values.len()))")
          .replace("(end - start, end == mask.len())","Ok((end - start, end == mask.len()))"))
canvas = (ticket/"sparse-page-color.rs").read_text()
db = sqlite3.connect(":memory:")
oracle = db.execute("select 1.0 + (0.25 - 1.0)*0.5, 1.0 + (0.5 - 1.0)*0.5, 1.0 + (0.0 - 1.0)*0.5").fetchone()
db.close()
assert oracle == (0.625,0.75,0.5)

unit=r'''
struct Picture { width:usize, pixels:Vec<[f64;3]> }
struct SparsePicture { width:usize, pixels:SparseColors }
struct Mask { left:usize, top:usize, width:usize, height:usize, values:Vec<f64> }
impl Mask {
    fn len(&self) -> usize { self.values.len() }
    fn at_local(&self, x: usize, y: usize) -> f64 { self.values[y * self.width + x] }
    fn at(&self,x:usize,y:usize)->f64 {
        if x<self.left||y<self.top||x>=self.left+self.width||y>=self.top+self.height {return 0.0}
        self.values[(y-self.top)*self.width+x-self.left]
    }
}
struct BlendSpan{next:usize}
struct SparseBlendSpan{next:usize}
MODEL
DENSE_BLEND
SPARSE_BLEND
fn main() {
    let count=40_000_000;
    let mut blank=SparseColors::new(count).unwrap();
    assert!(blank.retained_bytes()<65536);
    assert_eq!(blank.color(count-1),Some(WHITE));
    let before=blank.retained_bytes();
    let tile=size_of::<PageColor>()*COLORS_PER_TILE+size_of::<Option<ColorTile>>()*TILES_PER_INDEX;
    assert!(matches!(blank.color_mut(0,tile-1),Err(CanvasError::Capacity)));
    assert_eq!(blank.retained_bytes(),before);
    assert_eq!(blank.color(0),Some(WHITE));
    *blank.color_mut(0,tile).unwrap() = [0.625,0.75,0.5];
    assert_eq!(blank.color(0),Some(ORACLE));
    assert_eq!(blank.retained_bytes()-before,tile);
    assert_eq!(blank.color(COLORS_PER_TILE),Some(WHITE));
    *blank.color_mut(count-1,tile).unwrap() = [0.03125,0.125,0.5];
    assert!(matches!(blank.color_mut(count,usize::MAX),Err(CanvasError::Range)));
    assert!(blank.retained_bytes()<100_000);
    let width=267;
    let height=131;
    let length=width*height;
    let mut old=Picture{width,pixels:vec![[1.0;3];length]};
    let mut paged=SparsePicture{width,pixels:SparseColors::new(length).unwrap()};
    for pass in 0..28 {
        let span=Mask {
            left:pass*3,top:pass*2,width:width-90,height:height-70,
            values:(0..(width-90)*(height-70)).map(|i|((i*3+pass)%17) as f64/16.0).collect(),
        };
        let clip=Mask {
            left:pass*2,top:pass*3,width:width-88,height:height-65,
            values:(0..(width-88)*(height-65)).map(|i|((i*7+pass)%11) as f64/10.0).collect(),
        };
        let paint=|x:usize,y:usize|Some([(x%13) as f64/13.0,(y%59) as f64/59.0,(x%21) as f64/20.0,(y%17) as f64/16.0]);
        let multiply=pass%2==0;
        BlendSpan::new().advance(&mut old,&span,std::slice::from_ref(&clip),multiply,usize::MAX,paint);
        let mut cursor=SparseBlendSpan::new();
        while !cursor.advance(&mut paged,&span,std::slice::from_ref(&clip),multiply,91,paint).unwrap().1 {}
    }
    for (index,old) in old.pixels.iter().enumerate() {
        assert_eq!(paged.pixels.color(index).unwrap().map(f64::to_bits),old.map(f64::to_bits));
    }
    assert!(paged.pixels.retained_bytes() < length * size_of::<PageColor>());
}
'''
unit=unit.replace("MODEL",canvas).replace("DENSE_BLEND",blend).replace("SPARSE_BLEND",sparse).replace("ORACLE","["+ ", ".join(map(str,oracle))+"]")
with tempfile.TemporaryDirectory(prefix="sparse-colors-",dir=ticket/"🗑️generated") as directory:
    work=Path(directory)
    source=work/"colors.rs"
    source.write_text(unit)
    executable=work/("colors.exe" if sys.platform=="win32" else "colors")
    cmd=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(source)]
    subprocess.run(cmd+["-O","-o",str(executable)],check=True)
    subprocess.run([executable],check=True)
    subprocess.run(cmd+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"colors.rmeta")],check=True)
print("28 dense/sparse blend passes matched every channel bit; 40M white cells needed under 64 KiB before paint; SQLite sample and one-short admission passed")
