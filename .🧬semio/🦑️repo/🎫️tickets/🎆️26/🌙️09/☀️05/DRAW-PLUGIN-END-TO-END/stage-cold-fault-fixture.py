from pathlib import Path
import re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-poll-sync.DRAFT.patch","cold-fault-route.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").resolve();s=scope["staged"][p]
def function(start):
 i=s.index(start);j=s.index("{",i);n=1;k=j+1
 while n:
  if s[k]=="{":n+=1
  if s[k]=="}":n-=1
  k+=1
 return s[i:k]
method=function("    pub fn status_with_decoded_scoped(")
empty=function("    pub fn cold_unbound_terminal_empty(")
reported=function("pub fn reported_fault(")
fixture=(ticket/"cold-status-native.rs").read_text().replace("REPLACE_METHOD",method).replace("REPLACE_REPORTED",reported).replace("REPLACE_EMPTY",empty)
out=ticket/"🗑️generated/cold-authority/cold-status-native.rs";out.write_text(fixture)
print("Exact staged status extracted.")
