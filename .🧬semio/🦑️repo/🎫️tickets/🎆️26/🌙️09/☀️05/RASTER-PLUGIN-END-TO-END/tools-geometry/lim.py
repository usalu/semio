import pathlib,difflib,sys,json,glob,re,hashlib
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=done.get(rel,(None,None))[0] or f.read_text(encoding='utf-8'); new=done[rel][1] if rel in done else old
    for a,b in pairs:
        assert new.count(a)>=1,(rel[-70:],a); new=new.replace(a,b)
    done[rel]=(old,new)
F='🧰️framework/'; M=F+'🔨️modules/'; T=M+'⏱️trace/🧮️memory/'; P=F+'🛍️products/💻️os/🔨️modules/'
edit('.cargo/config.toml',[('--max-memory=536870912','--max-memory=1073741824')])
edit(T+'🦀️.rs',[('pub const GUEST_LINEAR_MEMORY_MAXIMUM_BYTES: usize = 536_870_912;','pub const GUEST_LINEAR_MEMORY_MAXIMUM_BYTES: usize = 1_073_741_824;'),('80 * 1_024 * 1_024 + 65_536','128 * 1_024 * 1_024 + 65_536')])
edit(T+'🟦️.ts',[('export const GUEST_LINEAR_MEMORY_MAXIMUM_BYTES = 536_870_912;','export const GUEST_LINEAR_MEMORY_MAXIMUM_BYTES = 1_073_741_824;'),('80 * 1_024 * 1_024 + 65_536','128 * 1_024 * 1_024 + 65_536')])
edit(T+'🧬️schema/🔣️.json',[('"const": 536870912,','"const": 1073741824,'),('512 MiB, the `maximum`','1 GiB, the `maximum`')])
edit(T+'🎚️grant/🧬️schema/🔣️.json',[('"defaultBytes": 536870912,','"defaultBytes": 1073741824,')])
edit(T+'🎚️grant/🧫️fixtures/🔣️.json',[('"wantedBytes": null, "minimumBytes": null, "grantedBytes": 536870912','"wantedBytes": null, "minimumBytes": null, "grantedBytes": 1073741824')])
dev=P+'🧑‍💻dev/🧪️tests/🧪️ticket-owned-browser-host-staging/🏗️profile-and-catalog-build/🟦️.ts'
edit(dev,[('--max-memory=536870912','--max-memory=1073741824')])
edit(P+'📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs',[('EDIT_MAXIMUM_BYTES + 16 * 1_024 * 1_024;','EDIT_MAXIMUM_BYTES + 64 * 1_024 * 1_024;')])
w=glob.glob(F+'**/🪢️wire-contracts/🟦️.ts',recursive=True)
w=[x for x in w if 'DOCUMENT_ARCHIVE_MAXIMUM_BYTES = EDIT_MAXIMUM_BYTES + 16' in pathlib.Path(x).read_text(encoding='utf-8')]
assert len(w)==1; edit(w[0],[('EDIT_MAXIMUM_BYTES + 16 * 1024 * 1024;','EDIT_MAXIMUM_BYTES + 64 * 1024 * 1024;')])
for rel in (P+'🔌️plugin/🗃️document/🗄️document-archive-load/admission.json',P+'🔌️plugin/🗃️document/🗄️document-archive-load/🧫️fixtures/📚️history-records/🔣️.json',P+'📡️spr/🧵️channel/🧪️tests/🧫️fixtures/📦️large-archive/🔣️.json',P+'📡️spr/🧵️channel/📦️archive/🧪️tests/🧫️fixtures/🧭️reopen-route/🔣️.json'):
    t=pathlib.Path(rel).read_text(encoding='utf-8')
    pairs=[(a,b) for a,b in (('83886080','134217728'),('83886081','134217729')) if a in t]
    edit(rel,pairs)
# command-size vectors
A=M+'🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🗃️archive.json'
Mi=1<<20
edit(A,[(pathlib.Path(A).read_text(encoding='utf-8'),json.dumps({"rows":[{"kind":k,"bytes":b,"admitted":a} for k,b,a in [(32,Mi,True),(32,32*Mi,True),(32,33*Mi,True),(32,60*Mi,True),(32,128*Mi,True),(32,128*Mi+65536,True),(32,128*Mi+65537,False),(43,96*Mi,True),(1,8*Mi,True),(1,8*Mi+1,False),(1,33*Mi,False)]]})+"\n")])
# image budget: three eighths of the archive
S='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/'
I=S+'✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🧪️tests/fixture.json'
BUD=50331648; OLD=31457280; FIT=4194304
s=pathlib.Path(I).read_text(encoding='utf-8')
st=lambda r:(r+2)//3*4
lines=s.split('\n')
for i,l in enumerate(lines):
    if '"entry"' not in l: continue
    row=json.loads(l.strip().rstrip(','))
    if row["heldBytes"]>0 and row["entry"]!="flatten-shrinking-an-overfull-document":
        row["heldBytes"]+=BUD-OLD
    if row["entry"]=="flatten-shrinking-an-overfull-document": row["heldBytes"],row["releasedBytes"]=100000000,30000000
    after=row["heldBytes"]-row.get("releasedBytes",0)+st(row["rawBytes"])
    row["admitted"]=not((after>BUD and after>row["heldBytes"]) or row["width"]*row["height"]>FIT)
    row["noticed"]=not row["admitted"]
    lines[i]="    "+json.dumps(row,separators=(', ',': ')).replace('{','{ ').replace('}',' }')+(',' if l.rstrip().endswith(',') else '')
n='\n'.join(lines)
n=n.replace('"archiveBytes": 83886080','"archiveBytes": 134217728').replace('"imageBytesBudget": %d'%OLD,'"imageBytesBudget": %d'%BUD)
big=st(2048*1536*4); filler=(BUD-big); fw,fh=2048,(filler//4*3//4)//2048
assert st(fw*fh*4)==filler,(filler,fh)
n=re.sub(r'"filler": \{ "width": \d+, "height": \d+ \}','"filler": { "width": %d, "height": %d }'%(fw,fh),n)
held=st(1024*1024*4)+filler
n=re.sub(r'("the replaced image[^}]*?"heldBytes": )\d+',r'\g<1>%d'%held,n)
n=re.sub(r'("another image still counts"[^}]*?"heldBytes": )\d+',r'\g<1>%d'%(held+8),n)
n=re.sub(r'("an image a second layer shows stays counted"[^}]*?"heldBytes": )\d+',r'\g<1>%d'%held,n)
json.loads(n); edit(I,[(s,n)])
edit(S+'🧬️schema/📢️fault-notices/🦀️.rs',[('31,457,280 bytes, about 5.9 million pixels','50,331,648 bytes, about 9.4 million pixels'),('31.457.280 Bytes belegen, etwa 5,9 Millionen Pixel','50.331.648 Bytes belegen, etwa 9,4 Millionen Pixel'),('31,457,280 bytes (30 MiB)','50,331,648 bytes (48 MiB)'),('31.457.280 Bytes (30 MiB)','50.331.648 Bytes (48 MiB)')])
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
(pathlib.Path(sys.argv[1])/'memory-1gib-archive-128-on-l2n.patch').write_text(diff,encoding='utf-8'); print(len(done),'files')
