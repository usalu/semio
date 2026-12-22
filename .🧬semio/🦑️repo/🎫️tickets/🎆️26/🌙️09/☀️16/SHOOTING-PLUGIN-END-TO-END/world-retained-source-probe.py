from pathlib import Path
import base64
import json
import os

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
module = next(root.glob("*framework/*products/*os/*modules/*infinite/*world/*scene/*asset-io/*retained-source/🦀️.rs"))
fixture = json.loads((module.parent / "🧪️tests" / "🔣️.json").read_text())
asset = next(root.glob("*framework/*modules/*assets/*abbau-aufbau/*forest-left.glb"))
out = ticket / "🗑️generated" / "world-retained-source"
out.mkdir(parents=True, exist_ok=True)
(out / "asset.url").write_text("data:model/gltf-binary;base64," + base64.b64encode(asset.read_bytes()).decode())
def q(s): return json.dumps(s, ensure_ascii=False)
lines = [f'#[path = {q(os.path.relpath(module, out))}] mod source;', 'use source::RetainedSource;', 'fn main() {', f'let input = {q(fixture["url"])}.to_owned(); let pointer = input.as_ptr();', 'let source = RetainedSource::new(input, 1024).unwrap(); assert_eq!(source.bytes().as_ptr(), pointer);', f'let mut a = source.reader({fixture["pageBytes"]}).unwrap(); let mut b = source.reader(1024).unwrap();', f'assert_eq!(a.next().unwrap(), {q(fixture["pages"][0])}.as_bytes()); a.cancel(); assert!(a.next().is_none());', 'assert_eq!(b.next().unwrap(), source.bytes()); assert!(b.next().is_none());', 'let source = RetainedSource::new(include_str!("asset.url").to_owned(), 200000).unwrap(); let mut reader=source.reader(16384).unwrap(); let mut copied=Vec::new(); while let Some(page)=reader.next() { assert!(page.len()<=16384); copied.extend_from_slice(page); } assert_eq!(copied, source.bytes());', 'let original = "data:application/octet-stream;base64,QUJD".to_owned(); let pointer = original.as_ptr(); let rejected=RetainedSource::new(original,8).unwrap_err(); assert_eq!(rejected.as_ptr(), pointer);', 'println!("retained source: original ownership, repeat reads, cancellation and {} bytes", copied.len());', '}']
lines.insert(-1, 'let backing=std::sync::Arc::new("prefix:data:a;base64,QQ==:suffix".to_owned()); let range=7..backing.len()-7; let ranged=RetainedSource::from_backing(backing.clone(),range.clone(),100).unwrap(); assert_eq!(ranged.bytes(), &backing.as_bytes()[range]); let rejected=RetainedSource::from_backing(backing.clone(),0..backing.len()+1,100).unwrap_err(); assert!(std::sync::Arc::ptr_eq(&rejected,&backing));')
(out / "probe.rs").write_text("\n".join(lines) + "\n")
print(out.relative_to(root))
