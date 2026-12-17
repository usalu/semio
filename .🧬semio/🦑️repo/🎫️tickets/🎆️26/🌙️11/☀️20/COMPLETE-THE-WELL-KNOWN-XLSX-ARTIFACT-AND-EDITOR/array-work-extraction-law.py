import hashlib,json,pathlib,re
base=pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor')
ticket=pathlib.Path(__file__).parent
stage=ticket/'🗑️generated'/'array-work-cut'
patch=(stage/'source.patch').read_text()
chunks=re.split(r'(?=^--- )',patch,flags=re.M)
verified=0
for name in ['array-command-job.rs','array-creation-work.rs','array-anchor-work.rs']:
 wanted='+++ b/'+str(base/'🧮️array-work'/name)
 matches=[c for c in chunks if wanted+'\n' in c]
 assert len(matches)==1,name
 lines=matches[0].splitlines(keepends=True)
 restored=''.join(line[1:] for line in lines if line.startswith('+') and not line.startswith('+++'))
 assert restored==(base/name).read_text(),name
 verified+=1
pre=json.loads((stage/'preimages.sha256.json').read_text())
for name,digest in pre.items():assert hashlib.sha256(pathlib.Path(name).read_bytes()).hexdigest()==digest,name
lockpre=json.loads((stage/'locks-preimages.sha256.json').read_text())
for name,digest in lockpre.items():assert hashlib.sha256(pathlib.Path(name).read_bytes()).hexdigest()==digest,name
for n in ['🎮️commands','🧮️reference-work']:
 text=(base/n/'📦️packages/🦀️rust/Cargo.toml').read_text()
 assert 'semio-s-artifact-stdio-xlsx-base-array-work' not in text
assert patch.count('pub use semio_s_artifact_stdio_xlsx_base_array_work::')==3
assert 'semio_s_artifact_stdio_xlsx_base_reference_work::{array_anchor_revision,array_creation_publication,array_range_cache}' in patch
stats=json.loads((stage/'source-law.json').read_text())
assert stats['newRustBytes']<262144 and stats['newActiveLines']<4000 and stats['maxPathBytes']<=256
print(json.dumps({'unchangedMovedFiles':verified,'verifiedPreimages':len(pre),'verifiedLockPreimages':len(lockpre),'arrayLeafBytes':stats['newRustBytes'],'result':'ok'}))
