"""🧹 Build a guarded bounded retry and paid-close hook patch."""
from pathlib import Path
from zipfile import ZipFile
import difflib,hashlib,json,sys
ticket=Path(__file__).resolve().parent;g=ticket/"🗑️generated";stage=g/"wgpu-typed-download-mounted-candidate-dec13.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest()=="7a821ce066ca720cc68c1486d72641325805501aee39174429edbc36d61ac410"
b="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
drain=b+"📤️SegmentedDownload/🟦️.ts";module=b+"🔌️PluginRuntime/🧩️module-loader/🟦️.ts"
with ZipFile(stage) as z:
 orig={p:z.read("tree/"+p).decode() for p in (drain,module)}
 def once(s,old,new):
  assert s.count(old)==1,old
  return s.replace(old,new)
 d=orig[drain];start=d.index("/** 🧹 Retains failed transfers");end=d.index("/** 🧹 Shares retained transfers",start)
 d=d[:start]+(ticket/"typed-download-retry-owner-dec13.ts").read_text()+"\n"+d[end:]
 m=orig[module]
 old='import { typedDownloadPortFromFundedCalls, type TypedDownloadReceipt, type TypedDownloadRead, type TypedDownloadRetirement } from "../../📤️SegmentedDownload/🟦️.ts";'
 new='import { typedDownloadPortFromFundedCalls, typedDownloadRetirementOwner, type TypedDownloadPort, type TypedDownloadReceipt, type TypedDownloadRead, type TypedDownloadRetirement } from "../../📤️SegmentedDownload/🟦️.ts";'
 m=once(m,old,new)
 marker='  const actorTimers = new Map<number, { actorId: string; dispose: () => void }>();'
 m=once(m,marker,'  const typedPorts = new Map<number, TypedDownloadPort>();\n'+marker)
 marker='        const typedPort = (token: TypedOperationToken) =>'
 m=once(m,marker,'        typedPorts.set(instanceId, port);\n'+marker)
 marker='          await retireInstanceLifecycle(instanceId, lease, owner);'
 m=once(m,marker,marker+'\n          const closedPort = typedPorts.get(instanceId);\n          if (closedPort) { typedDownloadRetirementOwner.confirmNativeClose(closedPort); typedPorts.delete(instanceId); }')
 modified={drain:d,module:m};lines=[]
 for path in (drain,module):lines+=difflib.unified_diff(orig[path].splitlines(keepends=True),modified[path].splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path)
 (ticket/"typed-download-retry-owner-dec13.guarded.patch").write_text("".join(lines))
 (ticket/"typed-download-retry-owner-dec13.guards.json").write_text(json.dumps({p:hashlib.sha256(orig[p].encode()).hexdigest() for p in orig},ensure_ascii=False,indent=2))
 if len(sys.argv)>1:
  out=Path(sys.argv[1]);out.mkdir(exist_ok=True)
  (out/"drain.ts").write_text(d);(out/"module.ts").write_text(m)
 print("patch",len(lines),"lines")
