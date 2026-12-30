from pathlib import Path
import json,subprocess,tempfile,zipfile
root=Path.cwd();ticket=next(Path('.🧬semio').rglob('REMODEL-PLUGIN-END-TO-END'));generated=ticket/'🗑️generated/28'
p=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files/🦀️.rs'
s=p.read_text();s=s.replace('#[path = "🖼️texture/🦀️.rs"]\nmod texture;\npub use texture::*;','',1);s=s.replace('#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;','',1)
fixture=json.loads((ticket/'🧪️obj-writer-turn.json').read_text());limit=fixture['textureChunk']*fixture['maxTextureChunksPerTurn']
harness=r'''
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let texture=std::fs::read(&args[1]).unwrap();
 let mesh=MeshFileMesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],uvs:vec![[0.,0.],[1.,0.],[0.,1.]],indices:vec![[0,1,2]],texture:Some(MeshTexture{bytes:texture,mime:MeshTextureMime::Png}),..Default::default()};
 let options=MeshFileOptions{format:MeshFileFormat::ObjZip,unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()};
 let mut bare=mesh.clone();bare.texture=None;let mut small_bare=MeshFileWriter::new(bare.clone(),options.clone()).unwrap();while !small_bare.step(1){}let bare_expected=small_bare.finish();let mut large_bare=MeshFileWriter::new(bare,options.clone()).unwrap();assert!(large_bare.step(4096));let bare_actual=large_bare.finish();assert_eq!(bare_actual,bare_expected);std::fs::write(&args[3],bare_actual).unwrap();
 let mut one=MeshFileWriter::new(mesh.clone(),options.clone()).unwrap();while !one.step(1){}let expected=one.finish();
 let mut batch=MeshFileWriter::new(mesh,options).unwrap();while !matches!(batch.parts[batch.part],Part::Texture){assert!(!batch.step(1));}
 let before=batch.out.len();let finished=batch.step(4096);let written=batch.out.len()-before;assert!(written<=LIMIT,"texture turn wrote {written} bytes");assert!(!finished);
 while !batch.step(4096){}let actual=batch.finish();assert_eq!(actual,expected);std::fs::write(&args[2],actual).unwrap();println!("texture_turn_bytes={written}");
}
'''.replace('LIMIT',str(limit));generated.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
 source=Path(work)/'writer.rs';binary=Path(work)/'writer';source.write_text(s+'\n'+harness)
 rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([rustc,'--edition=2024',str(source),'-o',str(binary)],check=True,timeout=12)
 result=subprocess.run([str(binary),str(generated/'obj-writer.png'),str(generated/'obj-writer.zip'),str(generated/'obj-writer-untextured.zip')],capture_output=True,text=True,timeout=10);print(result.stdout);print(result.stderr);assert result.returncode==0
 old=s.replace("        let mut texture_chunks = 0;\n", "", 1)
 guard="""            if matches!(self.parts[self.part], Part::Texture) {
                if texture_chunks == TEXTURE_CHUNKS_PER_STEP { return false; }
                texture_chunks += 1;
            }
"""
 assert guard in old
 old=old.replace(guard,"",1)
 baseline=harness.replace(f'assert!(written<={limit},"texture turn wrote {{written}} bytes");assert!(!finished);','let _ = finished;')
 assert baseline!=harness
 source.write_text(old+'\n'+baseline)
 subprocess.run([rustc,'--edition=2024',str(source),'-o',str(binary)],check=True,timeout=12)
 subprocess.run([str(binary),str(generated/'obj-writer.png'),str(generated/'obj-writer-baseline.zip'),str(generated/'obj-writer-untextured-baseline.zip')],check=True,capture_output=True,text=True,timeout=10)
 assert (generated/'obj-writer.zip').read_bytes()==(generated/'obj-writer-baseline.zip').read_bytes()
 assert (generated/'obj-writer-untextured.zip').read_bytes()==(generated/'obj-writer-untextured-baseline.zip').read_bytes()
 print('textured and untextured OBJ ZIP bytes match the former step behavior')
with zipfile.ZipFile(generated/'obj-writer.zip') as archive:
 assert archive.testzip() is None
 extracted=archive.read('texture.png')
 assert extracted==(generated/'obj-writer.png').read_bytes()
 (generated/'obj-writer-extracted.png').write_bytes(extracted)
 assert b'f 1/1 2/2 3/3' in archive.read('model.obj')
 print('Python zipfile verified entry CRC, texture bytes and OBJ geometry')

with zipfile.ZipFile(generated/'obj-writer-untextured.zip') as archive:
 assert archive.testzip() is None
 assert 'texture.png' not in archive.namelist()
 assert b'f 1/1 2/2 3/3' in archive.read('model.obj')
 print('Python zipfile verified untextured OBJ geometry and package CRC')
