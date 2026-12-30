import json, pathlib, subprocess
root=pathlib.Path.cwd();base=root/'🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode'
source=(base/'🦀️.rs').read_text();fixture=json.loads((base/'🎟️work/🧪️tests/🧫️owned-paged.json').read_text())
start='impl PagedPngRasterSource for RasterImage {';block=start+source.split(start,1)[1].split('\n}',1)[0]+'\n}'
pixels=','.join(str(v) for v in fixture['rgba'])
body='''extern crate self as semio_framework_value;
#[derive(Debug)] pub struct ValueError;pub enum ValueRefusalKind{InvalidValue}impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
pub struct RasterImage{pub width:u32,pub height:u32,pub pixels:Vec<u8>}
pub trait PagedPngRasterSource{fn width(&self)->u32;fn height(&self)->u32;fn byte_len(&self)->usize;fn byte_at(&self,index:usize)->Option<u8>;fn byte_depth(&self,index:usize)->Result<usize,ValueError>;}
'''+block+'''
fn main(){let mut image=RasterImage{width:W,height:H,pixels:vec![RGBA]};let p=image.pixels.as_ptr();let trait_ref:&dyn PagedPngRasterSource=&image;assert_eq!(trait_ref.width(),W);assert_eq!(trait_ref.height(),H);assert_eq!(trait_ref.byte_len(),L);for(i,&b) in image.pixels.iter().enumerate(){assert_eq!(trait_ref.byte_at(i),Some(b));assert_eq!(trait_ref.byte_depth(i).unwrap(),1)}assert_eq!(trait_ref.byte_at(L),None);assert!(trait_ref.byte_depth(L).is_err());assert_eq!(image.pixels.as_ptr(),p);image.pixels.clear();}'''.replace('RGBA',pixels).replace('W',str(fixture['width'])).replace('H',str(fixture['height'])).replace('L',str(len(fixture['rgba'])))
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/owned-png-hunk';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-','-o',str(out/'check')],input=body,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
print('actual owned raster adapter compiled; same backing, exact indexed bytes, out-of-range refusal')
