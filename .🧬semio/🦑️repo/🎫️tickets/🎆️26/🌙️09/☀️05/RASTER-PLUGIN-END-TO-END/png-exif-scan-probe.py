# 🧪️ Compare the exact incremental scanner with the existing TIFF parser.
import base64,json
from pathlib import Path
root=Path(__file__).resolve().parents[7]
ori=root/"🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs"
s=ori.read_text();start=s.index("#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]");end=s.index("/// ⏮️ The orientation an encoded JPEG",start);original=s[start:end]
base=root/"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64"
fixture=json.loads((base/"🎨️colour/🧪️tests/png-orientation.json").read_text())
module=(base/"🧭️exif/🦀️.rs").as_posix()
head=original+'\n#[path="'+module+'"] mod exif_scan;\nuse exif_scan::ExifScan;\nfn check(data:&[u8]){let expected=tiff_orientation(data).unwrap_or_default();let mut scan=ExifScan::default();for _ in 0..1000{let(done,n)=scan.step(data);assert!(n<=1);if done{assert_eq!(scan.orientation(),expected);return}}panic!("scan did not terminate");}\nfn main(){\n'
body=[]
for row in fixture["cases"]:
 data=base64.b64decode(row["file"]);at=8;block=b""
 while at+12<=len(data):
  length=int.from_bytes(data[at:at+4],"big");end=at+8+length
  if end+4>len(data):break
  if data[at+4:at+8]==b"eXIf":block=data[at+8:end];break
  at=end+4
 body.append('check(&['+','.join(map(str,block))+']);\n')
tail='''check(&[77,77,0,42,0,0,0,8,0,1,1,18,0,3,0,0,0,1,0,6]);check(&[]);check(&[73,73,42,0,255,255,255,255]);check(&[73,73,42,0,8,0,0,0,255,255]);
let mut both=vec![73,73,42,0,8,0,0,0,2,0,18,1,3,0,1,0,0,0,0,0,0,0,18,1,3,0,1,0,0,0,6,0];check(&both);both.truncate(20);check(&both);
let mut seed=1u32;for len in 0..96{for _ in 0..100{let mut b=vec![0u8;len];for v in &mut b{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);*v=(seed>>24) as u8;}check(&b);}}println!("incremental EXIF scanner agrees");}\n'''
(Path(__file__).parent/"🗑️generated/png-exif-scan.rs").write_text(head+"".join(body)+tail)
