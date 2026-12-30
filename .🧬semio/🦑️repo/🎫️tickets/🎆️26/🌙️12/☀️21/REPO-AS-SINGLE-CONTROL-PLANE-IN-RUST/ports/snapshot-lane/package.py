import difflib,os,pathlib,json,re
R=pathlib.Path('/Users/ueli/Documents/semio')
P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot'
out=[]
def change(path,new):
    old=(R/path).read_text() if (R/path).exists() else None
    a=[] if old is None else old.splitlines(keepends=True); b=new.splitlines(keepends=True)
    head=f'diff --git a/{path} b/{path}\n'+('new file mode 100644\n' if old is None else '')
    body=''.join(l if l.endswith('\n') else l+'\n\\ No newline at end of file\n' for l in difflib.unified_diff(a,b,'/dev/null' if old is None else 'a/'+path,'b/'+path))
    out.append(head+body)
def edit(path,anchor,text):
    s=(R/path).read_text(); assert anchor in s,(path,anchor)
    change(path,s.replace(anchor,text+anchor,1))
pkg=P+'/📦️packages/🦀️rust'
change(pkg+'/Cargo.toml','''[package]
workspace = "../../../../../../../../.."
name = "semio-framework-repo-snapshot-lane"
version = "0.1.0"
edition = "2024"
rust-version.workspace = true
description = "Native advance of the persistent source snapshot and its lanes"

[package.metadata.semio]
role = "tool"
id = "repo-snapshot-lane"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[[example]]
name = "snapshot-advance-interop"
path = "../../⏭️advance/🧪️tests/🦀️.rs"

[dependencies]
semio-framework-filesystem-stat-walk = { path = "../../../../../../../../🔨️modules/📁️filesystem/🚶️stat-walk/📦️packages/🦀️rust" }
semio-framework-hash = { workspace = true }
semio-framework-process-lease-transaction = { path = "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust" }
semio-framework-replica-lock = { path = "../../../../../🤝️shared-worktree/🔁️replica/🔒️lock/📦️packages/🦀️rust" }
serde = { workspace = true }
serde_json = { workspace = true }
''')
change(pkg+'/📋️project.json','{\n  "name": "@semio-tech/repo-snapshot-lane-rs",\n  "tags": [\n    "scope:framework",\n    "language:rust"\n  ]\n}\n')
edit('Cargo.toml','    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust",\n',f'    "{pkg}",\n')
lock=(R/'Cargo.lock').read_text()
entry='[[package]]\nname = "semio-framework-repo-snapshot-lane"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-filesystem-stat-walk",\n "semio-framework-hash",\n "semio-framework-process-lease-transaction",\n "semio-framework-replica-lock",\n "serde",\n "serde_json",\n]\n\n'
at=next(m.start() for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"',lock) if m.group(1)>'semio-framework-repo-snapshot-lane')
change('Cargo.lock',lock[:at]+entry+lock[at:])
edit(P+'/🔣️.json','  "incremental": {','  "settle": {"quietMilliseconds": 2000, "expiryMilliseconds": 600000},\n')
lines=(R/(P+'/🧬️schema/🔣️.json')).read_text().splitlines(keepends=True)
i=next(k for k,l in enumerate(lines) if l.strip().startswith('"incremental",'))
lines.insert(i,lines[i].replace('"incremental"','"settle"'))
j=next(k for k,l in enumerate(lines) if l.strip().startswith('"incremental": {'))
ind=lines[j][:len(lines[j])-len(lines[j].lstrip())]
lines.insert(j,ind+'"settle": {"type": "object", "additionalProperties": false, "required": ["quietMilliseconds", "expiryMilliseconds"], "properties": {"quietMilliseconds": {"type": "integer", "minimum": 0}, "expiryMilliseconds": {"type": "integer", "minimum": 1}}},\n')
new=''.join(lines); json.loads(new); change(P+'/🧬️schema/🔣️.json',new)
pathlib.Path(os.environ['OUT']+'/package.patch').write_text(''.join(out))
