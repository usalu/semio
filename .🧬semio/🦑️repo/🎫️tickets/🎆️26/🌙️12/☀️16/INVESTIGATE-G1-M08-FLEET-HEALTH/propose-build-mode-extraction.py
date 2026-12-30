from pathlib import Path
import difflib,hashlib,os
root=Path.cwd();ticket=Path(__file__).parent;base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");inv=base/"🧭️invocation/🟦️.ts";snap=base/"📸️snapshot/🎯️source/🟦️.ts";new=base/"🎚️mode/🧭️selection/🟦️.ts"
assert not new.exists();old=inv.read_text();snapshot=snap.read_text();start=old.index("export function buildModeConflictMessageV1");end=old.index("/** 🛠️",start);block=old[start:end];assert "export function resolveBuildModeV1" in block
interface="export interface SelectedBuildTargetModeV1 { readonly project:string;readonly target:string;readonly fixed?:\"prototype\"|\"release\";readonly default?:\"prototype\"|\"release\" }";assert old.count(interface)==1
imports="""import {extractOffloadFlagV1} from \"../../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts\";
import {buildModeEnvironment,readBuildMode} from \"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts\";
import {fixedTargetBuildMode} from \"../🟨️.mjs\";

type Selection={args:string[];env:Record<string,string|undefined>;watch?:string};
/** 📑️ Carries authored compiler intent from one selected target. */
"""+interface+"\n\n";candidate=imports+block.replace("environment: NodeJS.ProcessEnv","environment: Readonly<Record<string,string|undefined>>");digest=hashlib.sha256(candidate.encode()).hexdigest();recovery=root/".cache/f/preserved-held";folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
else:
 with os.fdopen(fd,"wb") as stream:stream.write(candidate.encode());stream.flush();os.fsync(stream.fileno())
changed=old[:start]+old[end:];changed=changed.replace("/** 📑️ Carries only authored compiler intent from one exact selected owner declaration. */\n"+interface+"\n","",1)
def one(a,b):
 global changed
 if changed.count(a)!=1:raise ValueError("unexpected context: "+a[:100])
 changed=changed.replace(a,b,1)
one("import {extractOffloadFlagV1} from \"../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts\";\n","")
one("import {buildModeEnvironment,readBuildMode} from \"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts\";","import {readBuildMode} from \"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts\";")
one("import {fixedTargetBuildMode} from \"../🎚️mode/🟨️.mjs\";","import {resolveBuildModeV1,type SelectedBuildTargetModeV1} from \"../🎚️mode/🧭️selection/🟦️.ts\";\nexport {buildModeConflictMessageV1,resolveBuildModeV1} from \"../🎚️mode/🧭️selection/🟦️.ts\";\nexport type {SelectedBuildTargetModeV1} from \"../🎚️mode/🧭️selection/🟦️.ts\";")
assert snapshot.count("../../🧭️invocation/🟦️.ts")==1;new_snapshot=snapshot.replace("../../🧭️invocation/🟦️.ts","../../🎚️mode/🧭️selection/🟦️.ts",1)
new_snapshot=new_snapshot.replace("A task that runs on the snapshot must declare literal outputs, a pattern or an unknown task is refused before anything starts.","A snapshot task must declare confined outputs; the selected build mode is resolved before patterns and unknown tasks are refused.",1)
out=[]
for path,a,b in ((inv,old,changed),(snap,snapshot,new_snapshot)):out.extend(difflib.unified_diff(a.splitlines(True),b.splitlines(True),fromfile=str(path),tofile=str(path),n=2))
(ticket/"🗑️generated/build-mode-extraction.patch").write_text("".join(out));(ticket/"🗑️generated/build-mode-extraction.json").write_text(__import__("json").dumps({"payload":digest,"new":str(new),"invocation":hashlib.sha256(old.encode()).hexdigest(),"snapshot":hashlib.sha256(snapshot.encode()).hexdigest()},indent=2)+"\n")
(ticket/"build-mode-extraction.md").write_text("# Build Mode Resolver Extraction\n\nUnapplied point-in-time proposal: move the existing build-mode resolver to a focused shared module, explicitly reexport its existing invocation API, and point snapshot planning to the shared module. No source was changed. The new module candidate is preserved outside the ticket at content hash `"+digest+"`; the two existing-file diffs are generated ticket output. Runtime closure, typechecking, existing invocation regressions and peer comparisons are required before application.\n")
print("candidate",digest,"invocation",hashlib.sha256(old.encode()).hexdigest(),"snapshot",hashlib.sha256(snapshot.encode()).hexdigest())
