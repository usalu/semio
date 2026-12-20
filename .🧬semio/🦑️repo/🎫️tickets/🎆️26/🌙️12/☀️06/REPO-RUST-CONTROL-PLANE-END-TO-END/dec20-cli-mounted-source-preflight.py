"""Static preflight for the Repo CLI's literal library and binary mounts.

Run from the paired checkout with repo tools exec --light python and this input.
Supply published checkout roots as optional operands. The probe follows explicit
Rust path declarations and adjacent ordinary module files, checks literal semio
extern aliases against the CLI manifest, and checks top-level binary repo_cli::
references against straightforward public declarations/reexports. Arbitrary
cfg combinations, nested visibility, semantic Rust resolution, build outputs,
workspace-wide endpoints and Cargo compiler correctness require the managed gate.
"""
import argparse,collections,pathlib,re,tomllib
P=pathlib.Path
parser=argparse.ArgumentParser(description='Inspect literal mounts and public entrypoint names of the native Repo CLI. This source probe does not type-check Rust.')
parser.add_argument('roots',nargs='*',type=P,default=[P.cwd()],help='live checkout or published retained roots')
stems=[path.resolve(strict=True) for path in parser.parse_args().roots]
reldir=P("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli")
found_issue=False
mount=re.compile(r'(?m)^\s*#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\n]+\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
plain=re.compile(r'(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
extern=re.compile(r'(?:\buse\s+|\bextern\s+crate\s+|(?<!\.)\b)(semio_[a-zA-Z0-9_]+)(?:\s*::|\s*as\s+|;)')
for root in stems:
 print('ROOT',root)
 base=root/reldir/'📦️packages/🦀️rust/Cargo.toml'
 doc=tomllib.loads(base.read_text()); deps=set()
 for block in (doc,*doc.get('target',{}).values()):
  for key in ('dependencies','dev-dependencies','build-dependencies'):deps.update(x.replace('-','_') for x in block.get(key,{}))
 pkg=doc['package']['name'].replace('-','_');deps.add(pkg)
 pending=[((base.parent/doc['lib']['path']).resolve(),'lib')]+[((base.parent/b['path']).resolve(),b['name']) for b in doc.get('bin',[])]
 seen=set();issues=collections.defaultdict(list)
 while pending:
  f,owner=pending.pop()
  if f in seen:continue
  seen.add(f)
  if len(seen)>420:raise RuntimeError('scope cap')
  if not f.is_file():issues['missing entry'].append((str(f),owner));continue
  if f.stat().st_size>262144:issues['over bound'].append((str(f),owner));continue
  text=f.read_text()
  for m in extern.finditer(text):
   if m[1] not in deps and not m[1].startswith('semio_project_'):
    lineno=text[:m.start(1)].count('\n')+1
    line=text.splitlines()[lineno-1].lstrip()
    if not line.startswith('//'):issues['missing literal extern'].append((str(f.relative_to(root)),lineno,m[1],line[:165]))
  named=set()
  for m in mount.finditer(text):
   child=(f.parent/m[1]).resolve();named.add(m[2])
   if not child.is_file():issues['missing explicit mount'].append((str(f.relative_to(root)),m[2],m[1]))
   else:pending.append((child,owner))
  for n in plain.findall(text):
   if n in named:continue
   possibles=[f.parent/(n+'.rs'),f.parent/n/'mod.rs',f.parent/f.stem/(n+'.rs'),f.parent/f.stem/n/'mod.rs']
   hits=list(dict.fromkeys(x for x in possibles if x.is_file()))
   if not hits:issues['unresolved conventional'].append((str(f.relative_to(root)),n))
   else:pending.extend((child,owner) for child in hits)
 facade=root/reldir/'🧭️repo-cli/🦀️.rs'
 public=set()
 for line in facade.read_text().splitlines():
  direct=re.match(r'^pub (?:mod|fn|type|struct|enum|const|static) (\w+)',line)
  if direct:public.add(direct[1])
  use=re.match(r'^pub use (.+);$',line)
  if use:
   path=use[1]
   if '{' in path and path.endswith('}'):
    public.update(item.strip().split(' as ')[-1] for item in path.split('{',1)[1][:-1].split(',') if item.strip())
   else:
    public.add(path.split(' as ')[-1] if ' as ' in path else path.rsplit('::',1)[-1])
 for binary in doc.get('bin',[]):
  source=(base.parent/binary['path']).resolve()
  for lineno,line in enumerate(source.read_text().splitlines(),1):
   if line.lstrip().startswith('//'):continue
   for name in re.findall(r'(?<![\w:])repo_cli::(\w+)',line):
    if name not in public:issues['missing public Repo CLI facade'].append((str(source.relative_to(root)),lineno,name))
 print('files',len(seen),'extern dependencies',len(deps),'public facade names',len(public))
 found_issue|=bool(issues)
 for kind,values in issues.items():
  print(kind,len(values))
  for v in values[:45]:print(v)

raise SystemExit(int(found_issue))
