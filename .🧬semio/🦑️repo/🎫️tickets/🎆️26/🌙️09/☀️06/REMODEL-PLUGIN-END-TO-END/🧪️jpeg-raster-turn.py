from pathlib import Path
import json,subprocess,tempfile
root=Path.cwd();ticket=next(Path('.🧬semio').rglob('REMODEL-PLUGIN-END-TO-END'))
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🪜️step-decoder/🦀️.rs"
s=source.read_text();start=s.index('    pub fn step(&mut self, data: &dyn JpgByteSource, unit_budget: usize)');opening=s.index('{',start);depth=0
for end in range(opening,len(s)):
 depth+=(s[end]=='{')-(s[end]=='}')
 if depth==0:break
method=s[start:end+1]
fixture=json.loads((ticket/'🧪️jpeg-raster-turn.json').read_text())
harness=r'''
#![allow(dead_code)]
trait JpgByteSource {} impl JpgByteSource for () {}
#[derive(Debug)] enum JpgError {Malformed(String)}
struct Component{id:u8,h_sampling:u8,v_sampling:u8}
struct Frame {components:Vec<Component>}
struct Header {frame:Frame,sof_marker:(),arithmetic:(),arithmetic_conditioning:(),scan_components:(),scan_parameters:(),quant_tables:(),huffman_tables:(),restart_interval:(),jfif_version:(),jfif_density_units:(),jfif_x_density:(),jfif_y_density:(),jfif_thumbnail:(),other_segments:()}
struct JpgNativeObservations {frame:Frame,sof_marker:(),arithmetic:(),arithmetic_conditioning:(),scan_components:(),scan_parameters:(),quant_tables:(),huffman_tables:(),restart_interval:()}
mod schema {pub mod snapshot {pub struct JpgImage {pub width:u32,pub height:u32,pub pixels:Vec<u8>,pub jfif_version:(),pub jfif_density_units:(),pub jfif_x_density:(),pub jfif_y_density:(),pub jfif_thumbnail:(),pub other_segments:()}}}
struct JpgSnapshot {schema:String,image:schema::snapshot::JpgImage}
const STDIO_JPG_DOCUMENT_SCHEMA:&str="test";
struct Transform{width:usize,height:usize}
struct JpgStepDecoder{output:(usize,usize),vmax:usize,hmax:usize,block:usize,mcu:usize,mcus_x:usize,row:usize,header:Option<Box<Header>>,rgba:Vec<u8>,transforms:Vec<Transform>,planes:Vec<Vec<u8>>,plane_dims:Vec<(usize,usize)>,banded:bool,observations:Option<JpgNativeObservations>}
fn ycbcr_to_rgb(_:f64,_:f64,_:f64)->(u8,u8,u8){unreachable!()}
impl JpgStepDecoder {
 fn step_entropy(&mut self,_:&dyn JpgByteSource,_:usize)->Result<bool,JpgError>{unreachable!()}
METHOD
}
fn decoder(w:usize,h:usize)->JpgStepDecoder{
 let frame=Frame{components:vec![Component{id:1,h_sampling:1,v_sampling:1}]};
 let header=Header{frame,sof_marker:(),arithmetic:(),arithmetic_conditioning:(),scan_components:(),scan_parameters:(),quant_tables:(),huffman_tables:(),restart_interval:(),jfif_version:(),jfif_density_units:(),jfif_x_density:(),jfif_y_density:(),jfif_thumbnail:(),other_segments:()};
 JpgStepDecoder{output:(w,h),vmax:1,hmax:1,block:8,mcu:h.div_ceil(8),mcus_x:1,row:0,header:Some(Box::new(header)),rgba:Vec::new(),transforms:vec![Transform{width:8,height:8}],planes:vec![(0..w*h).map(|n|(n%256)as u8).collect()],plane_dims:vec![(w,h)],banded:false,observations:None}
}
fn main(){
 let mut small=decoder(5,3);assert!(small.step(&(),2).unwrap().is_none());assert_eq!(small.rgba.len(),40,"only two rows may be initialized");let image=small.step(&(),2).unwrap().unwrap().image;assert_eq!((image.width,image.height),(5,3));
 let hex=image.pixels.iter().map(|b|format!("{b:02x}")).collect::<String>();println!("rgba={hex}");
 let mut large=decoder(2048,2048);assert!(large.step(&(),4).unwrap().is_none());assert_eq!(large.rgba.len(),32768,"only four rows may be initialized");println!("large_initial_bytes={}",large.rgba.len());
}
'''.replace('METHOD',method)
generated=ticket/'🗑️generated/28';generated.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
 source_file=Path(work)/'fixture.rs';binary=Path(work)/'fixture';source_file.write_text(harness)
 rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([rustc,'--edition=2024',str(source_file),'-o',str(binary)],check=True,timeout=12)
 result=subprocess.run([str(binary)],capture_output=True,text=True,timeout=10);print(result.stdout);print(result.stderr);assert result.returncode==0
 expected=''.join(f'{v:02x}{v:02x}{v:02x}ff' for v in fixture['grayValues']);assert 'rgba='+expected in result.stdout
 (generated/'jpeg-raster-rgba.bin').write_bytes(bytes.fromhex(next(line[5:] for line in result.stdout.splitlines() if line.startswith('rgba='))))
 assert 'large_initial_bytes='+str(fixture['cases'][1]['initialBytes']) in result.stdout
