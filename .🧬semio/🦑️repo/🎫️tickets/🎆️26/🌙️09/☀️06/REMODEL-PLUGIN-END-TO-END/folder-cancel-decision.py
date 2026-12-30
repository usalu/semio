import json,pathlib,re,sqlite3,subprocess
root=pathlib.Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load'
rows=json.loads((base/'🧪️tests/🔀️intent/📁️folder-cancel.json').read_text())
s=(base/'🦀️.rs').read_text()
m=re.search(r'#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\npub enum ActiveDocumentArchiveLoadState \{.*?\n\}',s,re.S);assert m
decision=re.search(r'#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\npub enum FolderArchiveCancelDecision.*?\n}\n',s,re.S)
extra=decision.group() if decision else ''
names={'pending':'Pending','running':'Running','ready':'Ready','cancelled':'Cancelled','fault':'Fault'}
def state(x): return 'Some(ActiveDocumentArchiveLoadState::'+names[x]+')' if x else 'None'
checks=[]
sql=sqlite3.connect(':memory:')
for r in rows:
    expected=sql.execute("""select case when ? is null then 'closed' when not ? or ? or ? in ('ready','fault') then 'refused' when ? is not null and ? != 'cancelled' then 'refused' when ?='cancelled' or ?='cancelled' then 'retire' when ? in ('pending','running') then 'request' else 'refused' end""",(r['state'],r['origin'],r['committed'],r['state'],r['target'],r['target'],r['state'],r['target'],r['state'])).fetchone()[0]
    assert expected==r['decision'],r
    checks.append('assert_eq!(folder_archive_cancel_decision('+str(r['origin']).lower()+','+state(r['state'])+','+state(r['target'])+','+str(r['committed']).lower()+'), FolderArchiveCancelDecision::'+r['decision'].capitalize()+');')
rs=m.group()+'\n'+extra+'\nfn main(){'+''.join(checks)+'}\n'
out=ticket/'🗑️generated/28/folder-cancel';out.mkdir(parents=True,exist_ok=True)
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc,'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
print('actual folder cancellation decision matches',len(rows),'neutral cases and independent SQLite')
