"""⚡️ Stage range scope revalidation without duplicating expansion snapshots."""
import json
from pathlib import Path

prior = Path(".cache/drcomp")
stage = Path(".cache/drfast")
manifest = json.loads((prior / "stage.json").read_bytes())
sources = {name:(prior/"tree"/name).read_bytes() for name in manifest["bases"]}
facade = next(name for name in sources if "ShellHost/🌳️tree-range" in name)
scheduler = next(name for name in sources if "ShellHelpers/🌳️tree-windows" in name)
host = next(name for name in sources if "🧩️shell-core-state" in name)

def change(path, old, new):
    old,new = old.encode(),new.encode()
    if sources[path].count(old) != 1:
        raise ValueError(f"Expected one anchor {path} {old[:90]}")
    sources[path] = sources[path].replace(old,new)

change(scheduler,"  readonly captureExpansion: (bodyKey: string) => TreeWindowExpansionV1;","  readonly expansionRevisionFor: (bodyKey: string) => number;\n  readonly captureExpansion: (bodyKey: string) => TreeWindowExpansionV1;")
change(scheduler,"    captureExpansion: (bodyKey) => {","    expansionRevisionFor: (bodyKey) => bodies.get(bodyKey)?.expansionRevision ?? emptyExpansionRevision,\n    captureExpansion: (bodyKey) => {")
change(scheduler,"  readonly captureExpansion?: (bodyKey: string) => TreeWindowExpansionV1 | undefined;","  readonly expansionRevisionFor?: (bodyKey: string) => number | undefined;\n  readonly captureExpansion?: (bodyKey: string) => TreeWindowExpansionV1 | undefined;")
change(host,"      captureExpansion: (bodyKey) => treeWindowSchedulerRef.current!.captureExpansion(bodyKey),","      expansionRevisionFor: (bodyKey) => treeWindowSchedulerRef.current!.expansionRevisionFor(bodyKey),\n      captureExpansion: (bodyKey) => treeWindowSchedulerRef.current!.captureExpansion(bodyKey),")
change(host,"      captureExpansion: (bodyKey) => treeWindowHost.captureExpansion?.(scoped(bodyKey)),","      expansionRevisionFor: (bodyKey) => treeWindowHost.expansionRevisionFor?.(scoped(bodyKey)),\n      captureExpansion: (bodyKey) => treeWindowHost.captureExpansion?.(scoped(bodyKey)),")
change(facade,"  if (!capability || !owner.retained.identity) return undefined;","  if (!capability || !owner.retained.identity) return undefined;\n  const { expansionRevisionFor, captureExpansion } = disclosure;\n  if (!expansionRevisionFor || !captureExpansion) return undefined;")
text = sources[facade].decode()
start = text.index("  const capture = (location: Location) => {")
end = text.index("  const stop = () =>",start)
scope = """  const matchesLocation = (location: Location) => current() && location.bodyKey === bodyKey
    && location.surface === store.getState().surface && validId(location.treeKey) && validId(bodyKey) && validId(activation);
  const captureScope = (location: Location): TreeRangeScope | undefined => {
    if (!matchesLocation(location)) return undefined;
    const expansionRevision = expansionRevisionFor(bodyKey);
    const revision = capability.revision(owner, surfaceKey, location.treeKey);
    if (expansionRevision === undefined || !Number.isSafeInteger(expansionRevision) || expansionRevision < 0
      || !revision || !/^[a-f0-9]{64}$/u.test(revision.documentRevision)
      || !Number.isSafeInteger(revision.selectionRevision) || revision.selectionRevision < 0) return undefined;
    return { activation, bodyKey, treeKey: location.treeKey, documentRevision: revision.documentRevision, expansionRevision, selectionRevision: revision.selectionRevision };
  };
"""
sources[facade]=(text[:start]+scope+text[end:]).encode()
change(facade,"      const cut = validId(path) ? capture(location) : undefined;\n      if (!cut) { anchor = undefined; return extend; }\n      if (!extend) { anchor = { treeKey: location.treeKey, path }; return false; }",
"      if (!validId(path) || !matchesLocation(location)) { anchor = undefined; return extend; }\n      if (!extend) { anchor = { treeKey: location.treeKey, path }; return false; }\n      const scope = captureScope(location);\n      if (!scope) return true;\n      const expansion = captureExpansion(bodyKey);\n      if (!expansion || expansion.revision !== scope.expansionRevision) return true;")
change(facade,"      const request = gate.prepare(cut.scope, start, path, cut.expansion);","      const request = gate.prepare(scope, start, path, expansion.open);")
change(facade,"          const live = active === controller && !controller.signal.aborted ? capture(location) : undefined;\n          const commit = live && gate.ready(ready, live.scope);","          const live = active === controller && !controller.signal.aborted ? captureScope(location) : undefined;\n          const commit = live && gate.ready(ready, live);")
for path,body in sources.items():
    u = stage / "tree" / path
    u.parent.mkdir(parents=True,exist_ok=True)
    with u.open("xb") as f: f.write(body)
manifest["id"]="draw-range-disclosure-hot-path"
manifest["title"]="Draw Range Disclosure Hot Path"
with (stage/"stage.json").open("x") as f: json.dump(manifest,f,ensure_ascii=False,indent=2)
print(len(sources),"guarded paths")
