from pathlib import Path
import json,sqlite3,subprocess
root=Path.cwd()
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/🎟️original'
source=(base/'🦀️.rs').read_text();f=json.loads((base/'🧪️tests/📏️archive-payload.json').read_text())
db=sqlite3.connect(':memory:')
for row in f['cases']:
 limit=f['memberMaximum'] if row['kind']=='member' else f['maximum']+65536
 verdict=db.execute('SELECT ? <= ? AND ? + ? <= ?', [row['next'],limit,row['used'],row['next'],f['maximum']]).fetchone()[0]
 assert bool(verdict)==row['accept'],row
print('SQLite independent bounds:',len(f['cases']),'vectors passed',flush=True)
start=source.find('fn archive_field_limit(')
if start<0:
 actual='fn archive_field_limit(_used:usize, maximum:usize)->Option<usize>{Some(maximum)}'
else:
 end=source.index('\n}',start)+2
 actual=source[start:end]
 assert 'archive_payload' in source and 'archive_field_limit(self.archive_payload' in source
checks=[]
for row in f['cases']:
 maximum=f['memberMaximum'] if row['kind']=='member' else f['maximum']+65536
 expect=str(row['accept']).lower()
 checks.append(f'assert_eq!(archive_field_limit({row["used"]},{maximum}).is_some_and(|x| {row["next"]}<=x),{expect});')
program='mod protocol {pub const DOCUMENT_ARCHIVE_MAXIMUM_BYTES:usize='+str(f['maximum'])+';}\n'+actual+'\nfn main(){'+''.join(checks)+'}\n'
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/payload-hunk';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=12)
print('extracted payload authority helper passed')
