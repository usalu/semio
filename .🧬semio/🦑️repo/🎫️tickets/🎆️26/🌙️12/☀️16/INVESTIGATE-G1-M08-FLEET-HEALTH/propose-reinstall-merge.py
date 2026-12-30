from pathlib import Path
import difflib,hashlib,json
root=Path.cwd()
ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs")
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
row=[x for x in rows if x.get("event")=="conflict-detected" and x.get("held") and x.get("path")==str(path)][-1]
recovery=root/".cache/f/preserved-held"
def get(name):
 digest=row[name];data=(recovery/digest/"payload").read_bytes()
 if hashlib.sha256(data).hexdigest()!=digest:raise ValueError(name+" digest")
 return data.decode()
base,local,peer=(get(x) for x in ("base","local","sha256"))
if path.read_text()!=local:raise ValueError("local source changed")
def once(text,old,new):
 if text.count(old)!=1:raise ValueError("expected one "+old)
 return text.replace(old,new,1)
expected=once(base,"use crate::repo_cli::installation::{active_installation, installation_root};","use semio_framework_repo_cli_launcher_context as version;\nuse semio_framework_repo_installation::{active_installation, installation_root};")
for name in ("publish_argv","guard","heal"):expected=once(expected,"pub(crate) fn "+name,"pub fn "+name)
expected=expected.replace("crate::repo_cli::version::","version::").replace("crate::repo_cli::entrypoint::command_words","version::command_words")
expected=once(expected,"use super::flight::Record;","use super::{flight::Record, version};")
if expected!=local:raise ValueError("local change differs from the examined module refactor")
merged=once(peer,"use semio_framework_repo_installation::{active_installation, installation_root};","use semio_framework_repo_cli_launcher_context as version;\nuse semio_framework_repo_installation::{active_installation, installation_root};")
merged=merged.replace("semio_framework_repo_cli_launcher_context::","version::")
merged=once(merged,"use super::flight::Record;","use super::{flight::Record, version};")
patch="".join(difflib.unified_diff(local.splitlines(True),merged.splitlines(True),fromfile=str(path),tofile=str(path),n=3))
(ticket/"🗑️generated/reinstall-merge.patch").write_text(patch)
(ticket/"reinstall-reconciliation.md").write_text("# Reinstall Policy Reconciliation\n\nThe held base and local version differ exactly by the checked module alias and visibility refactor. The held peer version replaces the old quiet timing keys with the shared source-flux policy and includes other peer changes. The proposed merge retains the complete peer version while preserving that local module alias and visibility; it has not been applied by this generator. All three inputs were SHA-verified from recovery, and the current source matched the held local bytes. A fresh peer comparison and Rust validation remain necessary.\n\nLocal: `%s`. Peer: `%s`. Base: `%s`. Candidate: `%s`.\n"%(row["local"],row["sha256"],row["base"],hashlib.sha256(merged.encode()).hexdigest()))
print("candidate sha256",hashlib.sha256(merged.encode()).hexdigest(),"patch bytes",len(patch))
