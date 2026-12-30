from pathlib import Path
import json,sqlite3,subprocess
root=Path.cwd()
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands'
source=(base/'🦀️.rs').read_text();fixture=json.loads((base/'🧪️extent.json').read_text())
db=sqlite3.connect(':memory:')
for row in fixture['cases']:
 values=row['inline']+row['paged']+row['members']
 total=db.execute('SELECT '+ ' + '.join('?' for _ in values),values).fetchone()[0]
 assert total==row['expected'],row['name']
print('SQLite arithmetic:',len(fixture['cases']),'vectors passed',flush=True)
if 'fn archive_extent(' in source:
 start=source.index('fn archive_extent(');end=source.index('\n}',start)+2
 actual=source[start:end]
 assert 'archive_extent(archive.parent_pack.len(), archive.parent_spr.len()' in source
else:
 start=source.index('    let parent_bytes = parent.as_ref()');end=source.index('    let admitted =',start)
 section=source[start:end].replace('protocol::record_document_archive_extent(', 'return ')
 section=section.replace('member.envelope_pack.len())));','member.envelope_pack.len()));')
 actual='struct Pages { pack: Vec<u8>, spr: Vec<u8> }\nstruct Member { envelope_pack: Vec<u8> }\nstruct Archive { parent_pack: Vec<u8>, parent_spr: Vec<u8>, members: Vec<Member> }\nfn archive_extent(a:usize,b:usize,c:usize,d:usize,members:impl Iterator<Item=usize>)->usize {\n let archive=Archive { parent_pack: vec![0;a], parent_spr: vec![0;b], members: members.map(|n|Member{envelope_pack:vec![0;n]}).collect() };\n let pages=Pages { pack: vec![0;c], spr: vec![0;d] }; let parent=if c+d>0{Some(&pages)}else{None};\n' + section + '}\n'
checks=[]
for row in fixture['cases']:
 a,b=row['inline'];c,d=row['paged'];members=','.join(str(v) for v in row['members'])
 checks.append(f'assert_eq!(archive_extent({a},{b},{c},{d},[{members}].into_iter()),{row["expected"]},"{row["name"]}");')
if 'fn archive_extent(' in source: checks.append('assert_eq!(archive_extent(usize::MAX,1,0,0,std::iter::empty()),usize::MAX);')
program=actual+'\nfn main(){'+''.join(checks)+'}\n'
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/extent-hunk'
out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=12)
print('isolated production hunk passed')
