from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
paths={"owner":base/"📜️declaration/👷️job/🧱️ownership/🦀️.rs","manifest":base/"📜️declaration/👷️job/🧱️ownership/📦️packages/🦀️rust/Cargo.toml","child":base/"📜️declaration/👷️job/🧱️ownership/🧯️cold-fault.rs","slot":base/"📜️declaration/👷️job/🧱️ownership/🧳️cold-terminal.rs","early":base/"📜️declaration/👷️job/🧱️ownership/🧯️cold-early.rs","host":base/"🌐host/🦀️.rs","lock":Path("Cargo.lock")}
paths={k:(root/p).resolve() for k,p in paths.items()};original={p:scope["staged"].get(p,p.read_text() if p.exists() else "") for p in paths.values()};updated=dict(original)
def edit(k,a,b):
 p=paths[k];assert updated[p].count(a)==1,(k,a,updated[p].count(a));updated[p]=updated[p].replace(a,b)
edit("owner",'#[path = "🧊️cold-authority.rs"]\npub mod cold_authority;','#[path = "🧊️cold-authority.rs"]\npub mod cold_authority;\n#[path = "🧯️cold-fault.rs"]\npub mod cold_fault;\n#[path = "🧳️cold-terminal.rs"]\npub mod cold_terminal;\n#[path = "🧯️cold-early.rs"]\npub mod cold_early;')
edit("host",'pub use semio_plugin_original_job_ownership::cold_authority;','pub use semio_plugin_original_job_ownership::{cold_authority, cold_fault, cold_terminal, cold_early};')
a='semio-framework-job = { path = "../../../../../../../../../🔨️modules/🧵️job/📦️packages/🦀️rust" }'
b='semio-framework-diagnostic = { path = "../../../../../../../../../🔨️modules/⚠️diagnostic/📦️packages/🦀️rust" }\n'+a
edit("manifest",a,b)
assert not updated[paths["child"]];updated[paths["child"]]=(ticket/"cold-fault-carrier.rs").read_text()
assert not updated[paths["slot"]];updated[paths["slot"]]=(ticket/"cold-terminal-slot.rs").read_text()
assert not updated[paths["early"]];updated[paths["early"]]=(ticket/"cold-early-refusals.rs").read_text()
p=paths["lock"]
for package, additions in (("semio-plugin-original-job-ownership",("semio-framework-diagnostic","semio-framework-hash","semio-os-kernel")),("semio-plugin-actor-host",("semio-plugin-original-job-ownership",)),("semio-plugin-reactor-surfaces",("semio-plugin-actor-host",))):
 s=updated[p]; marker='name = "'+package+'"\n';assert s.count(marker)==1
 i=s.index(marker);start=s.index('dependencies = [\n',i)+len('dependencies = [\n');end=s.index(']\n',start);lines=s[start:end].splitlines();deps=[line.strip().strip(',').strip('"') for line in lines]
 for name in additions:
  if name not in deps:deps.append(name)
 deps.sort();updated[p]=s[:start]+''.join(' "'+name+'",\n' for name in deps)+s[end:]
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),updated[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket/"cold-fault-carrier.DRAFT.patch").write_text(patch)
print("Cold fault carrier and lock dependencies staged.")
