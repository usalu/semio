from difflib import unified_diff
from pathlib import Path
import json
import sys
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx")
old=p.read_text(encoding="utf-8")
new=old.replace("import { hashKeptArtifactV1, verifyKeptArtifactV1 }","import { hashArchivedArtifactV1, hashKeptArtifactV1, verifyKeptArtifactV1 }",1)
a='''    const refused = boundOpenRefusedV1(documentLibraryModeV1(core.localDataDir), bind !== null, uiLocaleRef.current);'''
b='''    const library = documentLibraryModeV1(core.localDataDir);
    const refused = boundOpenRefusedV1(library, bind !== null && bind.captureAction === undefined, uiLocaleRef.current);'''
assert new.count(a)==1
new=new.replace(a,b)
a='''          let snapshot: Readonly<{ hash: string; size: number }> | undefined;
          const kept = await keepProgramDocument'''
b='''          let snapshot: Readonly<{ hash: string; size: number }> | undefined;
          if (library) {
            await core.documents.keepVerifiedImportedProgramV1(owner.handle, owner.app, instanceId, importedDocumentNameV1(pickedName), task.signal, async (archive) => {
              snapshot = await hashArchivedArtifactV1({
                handle: owner.handle, appId: owner.app.id,
                drain: (hidden) => core.documentAttachmentLane(owner.handle, hidden).drain(),
              }, artifactId, archive, task.signal, identity.base_revision);
              const current = await owner.handle.readAppDocumentIdentity(instanceId);
              if (current.parent_document_id !== artifactId || current.base_revision !== identity.base_revision || current.app_instance_id !== instanceId) throw new Error("natural-file.archive-owner-changed");
            });
            if (snapshot === undefined) throw new Error("natural-file.capture-source-unavailable");
            return { artifactId, snapshot, retireImportedInstance: true } as const;
          }
          const kept = await keepProgramDocument'''
assert new.count(a)==1
new=new.replace(a,b)
if '--test-overlay' in sys.argv:
    print(json.dumps({str(p):new},ensure_ascii=False))
else:
    print(''.join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p))),end='')

