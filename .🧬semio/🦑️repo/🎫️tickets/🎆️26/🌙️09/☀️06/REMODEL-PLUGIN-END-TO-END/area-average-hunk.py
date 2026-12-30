import json, pathlib, subprocess, sys
root=pathlib.Path.cwd()
base=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files'
source=(base/'🖼️texture/🦀️.rs').read_text()
law=json.loads((base/'🧪️tests/🧫️fixtures/🧩️area-average.json').read_text())
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/area-average-hunk';out.mkdir(parents=True,exist_ok=True)
def extract(start,end): return start+source.split(start,1)[1].split(end,1)[0]+end
preamble='struct ImageRgba8 { width:u32, height:u32, data:Vec<u8> }\n'
if sys.argv[1]=='old':
 overlap=extract('fn overlaps(', '\n}')
 old=extract('fn average_row(', '\n}')
 old=old.replace('target: &mut ImageRgba8, y: u32)', 'target: &mut ImageRgba8, y: u32, count: &mut usize)').replace('for (column, width) in overlaps(source.width, target.width, x) {','for (column, width) in overlaps(source.width, target.width, x) { *count += 1;')
 body=preamble+overlap+'\n'+old+'\nfn main(){let s=ImageRgba8{width:2048,height:2048,data:vec![0;2048*2048*4]};let mut t=ImageRgba8{width:1024,height:1024,data:vec![0;1024*1024*4]};let mut n=0;average_row(&s,&mut t,0,&mut n);assert!(n<=1024,"old scaler averages {n} source samples in one unit");}'
else:
 constant=extract('const AVERAGE_SAMPLES: usize = ', ';')
 cursor=extract('#[derive(Default)]\nstruct AverageCursor {','\n}')
 helper=extract('fn average_step(', '\n}')
 cases=[]
 for index,row in enumerate(law['cases']):
  w,h,tw,th=(row[k] for k in ['width','height','targetWidth','targetHeight'])
  name=str(out/('case-'+str(index)+'.raw'))
  cases.append('''{let(w,h,tw,th)=(W,H,TW,TH);let mut data=Vec::new();for y in 0..h{for x in 0..w{data.extend_from_slice(&[(x%251)as u8,(y%241)as u8,((x*3+y*5)%256)as u8,((x+y)%256)as u8]);}}let source=ImageRgba8{width:w,height:h,data};let mut target=ImageRgba8{width:tw,height:th,data:vec![0;(tw*th*4)as usize]};let mut c=AverageCursor::default();let mut steps=0;while c.y<th{let n=average_step(&source,&mut target,&mut c);assert!(n>0&&n<=AVERAGE_SAMPLES);steps+=1;}std::fs::write(NAME,target.data).unwrap();println!("{steps}");}'''.replace('TW',str(tw)).replace('TH',str(th)).replace('W',str(w)).replace('H',str(h)).replace('NAME',json.dumps(name, ensure_ascii=False)))
 body=preamble+constant+'\n'+cursor+'\n'+helper+'\nfn main(){'+''.join(cases)+'}'
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
r=subprocess.run([rustc,'--edition=2021','-O','-','-o',str(out/'check')],input=body,text=True,capture_output=True,timeout=12)
if r.returncode: print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out/'check')],capture_output=True,text=True,timeout=30);print(r.stdout+r.stderr);raise SystemExit(r.returncode)
