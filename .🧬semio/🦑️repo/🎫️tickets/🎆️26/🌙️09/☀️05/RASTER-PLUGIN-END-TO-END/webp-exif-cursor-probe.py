# 🧪️ Drive the exact metadata cursor against the synchronous reference and neutral Sharp rows.
import json
from pathlib import Path
root=Path(__file__).resolve().parents[7]
p=root/"🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🦀️.rs";s=p.read_text();code=s[s.index("fn chunk("):s.index("/// 🧵️ One WebP decode")].replace("#[cfg(test)]\n","");fixture=json.loads((root/"🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/exif.json").read_text());program="const MAXIMUM_CHUNKS:usize=4096;\n"+code+"\nfn check(data:&[u8]){let expected=exif_orientation_block(data);let mut cursor=WebpExifChunks::default();for _ in 0..data.len()+100{let(done,n)=cursor.step(data);assert!(n<=1);if done{break}}assert!(cursor.done());let got=cursor.range().map(|(s,e)|&data[s..e]);assert_eq!(got,expected);assert_eq!(cursor.step(data),(true,0));}\nfn main(){\n"
for row in fixture["rows"]:
 data=",".join(map(str,row["data"]));program+=f"let data=vec![{data}];check(&data);for n in 0..data.len(){{check(&data[..n]);}}let mut short=data.clone();short[4..8].copy_from_slice(&558u32.to_le_bytes());check(&short);\n"
program+='let mut data=vec![82,73,70,70,4,0,0,0,87,69,66,80];for _ in 0..4097{data.extend_from_slice(b"JUNK");data.extend_from_slice(&0u32.to_le_bytes());}let size=(data.len()-8) as u32;data[4..8].copy_from_slice(&size.to_le_bytes());check(&data);println!("WebP EXIF cursor agrees and reads at most one byte");}\n'
(Path(__file__).parent/"🗑️generated/webp-exif-cursor.rs").write_text(program)
