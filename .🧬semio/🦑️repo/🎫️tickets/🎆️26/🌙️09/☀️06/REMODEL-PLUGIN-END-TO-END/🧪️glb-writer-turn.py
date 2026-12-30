from pathlib import Path
import json,subprocess,struct
root=Path.cwd();ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END';generated=ticket/'🗑️generated/28'
p=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files/🦀️.rs'
s=p.read_text().replace('#[path = "🖼️texture/🦀️.rs"]\nmod texture;\npub use texture::*;','',1).replace('#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;','',1)
fixture=json.loads((p.parent/'🧪️tests/🧫️fixtures/🔣️.json').read_text())['glbTextureTurn'];limit=fixture['chunkBytes']*fixture['maximumChunks']
harness=r'''
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let texture=std::fs::read(&args[1]).unwrap();
 let mesh=MeshFileMesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],uvs:vec![[0.,0.],[1.,0.],[0.,1.]],indices:vec![[0,1,2]],texture:Some(MeshTexture{bytes:texture,mime:MeshTextureMime::Png}),..Default::default()};
 let options=MeshFileOptions{format:MeshFileFormat::Glb,unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()};
 let mut bare=mesh.clone();bare.texture=None;let mut single=MeshFileWriter::new(bare.clone(),options.clone()).unwrap();while !single.step(1){}let mut bulk=MeshFileWriter::new(bare,options.clone()).unwrap();assert!(bulk.step(4096));let untextured=bulk.finish();assert_eq!(untextured,single.finish());std::fs::write(&args[3],untextured).unwrap();
 let mut one=MeshFileWriter::new(mesh.clone(),options.clone()).unwrap();while !one.step(1){}let expected=one.finish();
 let mut batch=MeshFileWriter::new(mesh,options).unwrap();while !matches!(batch.parts[batch.part],Part::Texture){assert!(!batch.step(1));}
 let before=batch.out.len();let finished=batch.step(4096);let written=batch.out.len()-before;assert!(written<=LIMIT,"texture turn wrote {written} bytes");assert!(!finished);
 while !batch.step(4096){}let actual=batch.finish();assert_eq!(actual,expected);std::fs::write(&args[2],actual).unwrap();println!("GLB texture turn: {written} bytes");
}
'''.replace('LIMIT',str(limit));generated.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';binary=generated/'glb-writer-check'
subprocess.run([str(rustc),'--edition=2024','-','-o',str(binary)],input=s+'\n'+harness,text=True,check=True,timeout=12)
subprocess.run([str(binary),str(generated/'obj-writer.png'),str(generated/'glb-writer.glb'),str(generated/'glb-writer-bare.glb')],check=True,timeout=10)
guard='''            if matches!(self.parts[self.part], Part::Texture) {
                if texture_chunks == TEXTURE_CHUNKS_PER_STEP { return false; }
                texture_chunks += 1;
            }
'''
assert guard in s
old=s.replace(guard,'',1).replace('        let mut texture_chunks = 0;\n','',1)
legacy=harness.replace(f'assert!(written<={limit},"texture turn wrote {{written}} bytes");assert!(!finished);','let _ = finished;')
subprocess.run([str(rustc),'--edition=2024','-','-o',str(binary)],input=old+'\n'+legacy,text=True,check=True,timeout=12)
subprocess.run([str(binary),str(generated/'obj-writer.png'),str(generated/'glb-writer-baseline.glb'),str(generated/'glb-writer-bare-baseline.glb')],check=True,timeout=10)
assert (generated/'glb-writer-bare.glb').read_bytes()==(generated/'glb-writer-bare-baseline.glb').read_bytes()
a=(generated/'glb-writer.glb').read_bytes();assert a==(generated/'glb-writer-baseline.glb').read_bytes()
magic,version,total=struct.unpack_from('<4sII',a);assert (magic,version,total)==(b'glTF',2,len(a))
n,kind=struct.unpack_from('<I4s',a,12);assert kind==b'JSON';gltf=json.loads(a[20:20+n]);size,kind=struct.unpack_from('<I4s',a,20+n);assert kind==b'BIN\0';binary_chunk=a[28+n:28+n+size];view=gltf['bufferViews'][gltf['images'][0]['bufferView']];image=binary_chunk[view.get('byteOffset',0):view.get('byteOffset',0)+view['byteLength']];assert image==(generated/'obj-writer.png').read_bytes();(generated/'glb-writer-image.png').write_bytes(image);print('baseline byte parity, GLB header, JSON image view and PNG bytes match')
