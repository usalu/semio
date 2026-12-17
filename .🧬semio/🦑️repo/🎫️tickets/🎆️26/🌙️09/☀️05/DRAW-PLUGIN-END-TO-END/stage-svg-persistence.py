from pathlib import Path
from difflib import unified_diff
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts")
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
s=p.read_text()
h=(t/'svg-replacement-persistence-candidate.ts').read_text()
marker='/**\n * 📦️ Loads a pack and spr pair'
assert s.count(marker)==1
s=s.replace(marker,h+'\n'+marker)
marker='    const ownedLoad = operation === undefined ? undefined : core.operationDocumentLoads.begin(baseSession.pluginId, operation, current);'
assert s.count(marker)==1
s=s.replace(marker,'    const persistReplacement = captureReplacementPersistenceV1(core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, operation !== undefined, current, core.failDocumentBackbone);\n'+marker)
marker='      ownedLoad?.finish(loaded);'
assert s.count(marker)==1
s=s.replace(marker,marker+'\n      persistReplacement(loaded);')
a=p.read_text().splitlines(keepends=True)
(t/'svg-replacement-persistence-candidate.patch').write_text(''.join(unified_diff(a,s.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p))))
