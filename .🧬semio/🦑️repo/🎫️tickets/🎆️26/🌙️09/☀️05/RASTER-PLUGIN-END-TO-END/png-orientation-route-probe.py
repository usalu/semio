"""🧪️ Extract the real PNG publication branch into a dependency-free route witness."""
from pathlib import Path
root=Path(__file__).resolve().parents[7]
p=root/"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs"
s=p.read_text();start=s.index('if let Some((image,receipt))=value{',s.index(' 4=>{if self.metadata.is_none()'));start+=len('if let Some((image,receipt))=value{');end=s.index('let mut receipt=receipt;',start);body=s[start:end]
head="""#[derive(Clone,Copy,PartialEq,Eq)]enum Orientation{NoTransforms,Rotate90}
#[derive(Debug)]struct RasterImage(u8);
struct Ingress{orientation:Orientation,image:Option<RasterImage>,stored:Option<RasterImage>,phase:u8}
impl Ingress{fn publish(&mut self,image:RasterImage){
"""
tail="""}}
#[test]fn transformed_png_is_not_published_unrotated(){let mut i=Ingress{orientation:Orientation::Rotate90,image:None,stored:None,phase:4};i.publish(RasterImage(1));assert!(i.image.is_none());assert_eq!(i.stored.as_ref().unwrap().0,1);assert_eq!(i.phase,6);}
#[test]fn normal_png_remains_direct(){let mut i=Ingress{orientation:Orientation::NoTransforms,image:None,stored:None,phase:4};i.publish(RasterImage(1));assert_eq!(i.image.as_ref().unwrap().0,1);assert!(i.stored.is_none());assert_eq!(i.phase,5);}
"""
(Path(__file__).parent/"🗑️generated/png-orientation-route.rs").write_text(head+body+tail)
