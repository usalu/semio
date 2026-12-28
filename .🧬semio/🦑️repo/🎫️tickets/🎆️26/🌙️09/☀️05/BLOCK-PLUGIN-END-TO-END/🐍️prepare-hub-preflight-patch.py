"""🧾️ Prepare selected-cut structural preflight without editing build owners."""

from difflib import unified_diff
from pathlib import Path

root = Path.cwd()
ticket = Path(__file__).parent
settler = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts")
driver = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts")
changes = {}


def change(path, before, after):
    """✂️ Require one current-source anchor before proposing each change."""
    current = changes.get(path, (root / path).read_text())
    if current.count(before) != 1:
        raise ValueError(f"Expected one anchor in {path}")
    changes[path] = current.replace(before, after, 1)


change(settler, 'const limits=Object.freeze({maximumBytes:16777216,maximumLines:65536});', 'class IncompleteSnapshotMembersV1 extends Error {}\nconst limits=Object.freeze({maximumBytes:16777216,maximumLines:65536});')
change(settler, 'concurrency?:number;strict?:boolean;language?:CargoLockLanguageV1;', 'concurrency?:number;strict?:boolean;requireCompleteMembers?:boolean;refuse?:(error:unknown)=>boolean;language?:CargoLockLanguageV1;')
change(settler, '     if(broken.length){\n      const detail=', '     if(broken.length){\n      if(input.requireCompleteMembers)throw new IncompleteSnapshotMembersV1(broken.map(row=>row.directory+" ("+row.reason+")").join(", "));\n      const detail=')
change(settler, 'if(strict)failures.push(Error(say("refused",language,{root:label,detail}),{cause:error}));', 'if(strict||error instanceof IncompleteSnapshotMembersV1||input.refuse?.(error))failures.push(Error(say("refused",language,{root:label,detail}),{cause:error}));')
before = ' const protectedLocks=new Set(input.protectedLocks??[]),roots=(input.scope?await scopedSnapshotLockRootsV1({...input.scope,stage,files,signal,language}):snapshotLockRootsV1(files)).filter(root=>!protectedLocks.has(root?root+"/"+policy.lockName:policy.lockName)),changed:string[]=[],failures:Error[]=[];'
after = ''' const protectedLocks=new Set(input.protectedLocks??[]),selectedRoots=input.scope?await scopedSnapshotLockRootsV1({...input.scope,stage,files,signal,language}):snapshotLockRootsV1(files);
 if(input.requireCompleteMembers&&selectedRoots.some(root=>protectedLocks.has(root?root+"/"+policy.lockName:policy.lockName)))throw Error("Selected Cargo lock is protected from settlement");
 const roots=selectedRoots.filter(root=>!protectedLocks.has(root?root+"/"+policy.lockName:policy.lockName)),changed:string[]=[],failures:Error[]=[];'''
change(settler, before, after)
anchor = 'import {settleSnapshotCargoLocksV1,stagedCargoLockEnsurerV1,type SnapshotLockEnsureV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";'
change(driver, anchor, anchor + '\nimport {CargoLockRefusedV1,cargoLockMissingPathManifestV1} from "../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";')
before = '  return settleSnapshotCargoLocksV1(scope.kind==="unscoped"?{...input,ensure}:{...input,ensure,scope:{manifests:scope.manifests,workspaceManifest}});'
after = '''  if(mode==="release"&&pluginIds.size&&scope.kind!=="scoped")throw Error("Selected release Cargo lock scope required");
  if(scope.kind==="unscoped")return settleSnapshotCargoLocksV1({...input,ensure});
  const release=mode==="release"&&pluginIds.size>0;
  return settleSnapshotCargoLocksV1({...input,ensure,...release?{memo:false as const,requireCompleteMembers:true,refuse:(error:unknown)=>error instanceof CargoLockRefusedV1&&cargoLockMissingPathManifestV1(error.diagnostic.stderr+"\\n"+error.diagnostic.stdout)!==null}:{},scope:{manifests:scope.manifests,workspaceManifest,...release?{unresolved:"refuse" as const}:{}}});'''
change(driver, before, after)
change(driver, '...(snapshotLockScoped&&selected?{snapshotSettle:componentSnapshotLockSettlementV1(repoRoot,selected,mode,plan)}:{})', '...((snapshotLockScoped||mode==="release")&&selected?{snapshotSettle:componentSnapshotLockSettlementV1(repoRoot,selected,mode,plan)}:{})')
output = ticket / "🗑️generated/📄️hub-preflight.patch"
output.parent.mkdir(parents=True, exist_ok=True)
parts = []
for path, after in changes.items():
    if len(str(root / path)) > 256:
        raise ValueError(f"Path exceeds limit: {path}")
    before = (root / path).read_text()
    parts.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))
output.write_text("".join(parts))
print(f"Prepared {len(changes)} guarded changes in {output}")
