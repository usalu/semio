from pathlib import Path
import difflib
import json
import sys

ticket=Path(__file__).parent
opener=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts")
library=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts")
shell=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx")
changes={}
def edit(path, old, new):
    live=changes.get(path,path.read_text(encoding="utf-8"))
    if live.count(old)!=1:
        raise RuntimeError(f"Unmatched edit for {path.name}: {old[:80]}")
    changes[path]=live.replace(old,new,1)

edit(opener,'birth: "reference" | "blank" = "reference"','options: Readonly<{ birth?: "blank"; expectedDocumentId?: string }> = {}')
edit(opener,'    if (stored !== null) await awaitBrowserOpeningPhaseV1', '''    if (options.expectedDocumentId !== undefined && (stored === null || stored.recovered)) throw new Error("browser-document.stored-source-unavailable");
    if (stored !== null) await awaitBrowserOpeningPhaseV1''')
edit(opener,'if (birth === "blank" && program.initializeNew)','if (options.birth === "blank" && program.initializeNew)')
edit(opener,'    if (documentId === null) throw new Error("browser-document.identity-unavailable");', '''    if (documentId === null) throw new Error("browser-document.identity-unavailable");
    if (options.expectedDocumentId !== undefined && documentId !== options.expectedDocumentId) throw new Error("browser-document.identity-mismatch");''')
edit(opener,'}, signal, "blank")','}, signal, { birth: "blank" })')

edit(library,'import {BrowserStoreErrorV1,','import {BROWSER_STORE_POLICY_V1,BrowserStoreErrorV1,')
edit(library,' create(name:string,schema:string,origin?:string):Promise<string>;', ''' create(name:string,schema:string,origin?:string):Promise<string>;
 keepLinkedArchive(name:string,schema:string,documentId:string,archive:Uint8Array,prepare:(id:string,custody:BrowserCustodyAuthorityV1)=>Promise<readonly string[]>,signal:AbortSignal):Promise<string>;''')
edit(library,'/** 📚️ The library over the browser store', '''/** 🗝️ Maps an exact artifact identity to the browser key reserved for kept links. */
export function linkedBrowserDocumentKeyV1(documentId: string): string | null {
 const key = `artifact:${documentId}`;
 return documentId.length && key.length <= schema.definitions.Id.maxLength ? key : null;
}

/** 📚️ The library over the browser store''')
edit(library,'  rename:(id,name)=>store.rename(id,name),', '''  async keepLinkedArchive(name,kind,documentId,archive,prepare,signal){
   const id=linkedBrowserDocumentKeyV1(documentId);
   if(id===null)throw new BrowserStoreErrorV1("failed");
   signal.throwIfAborted();
   if(archive.byteLength>BROWSER_STORE_POLICY_V1.maximumBytes)throw new BrowserStoreErrorV1("quota");
   const bytes=Uint8Array.from(archive);
   return publish(id,async custody=>{
    const references=await prepare(id,custody);
    signal.throwIfAborted();
    const expected=[...new Uint8Array(await crypto.subtle.digest("SHA-256",bytes))].map(value=>value.toString(16).padStart(2,"0")).join("");
    await store.openReserved(id,name,kind,bytes,references,custody,signal);
    signal.throwIfAborted();
    const saved=await store.savedSnapshot(id);
    signal.throwIfAborted();
    if(saved?.head.revision!==1||saved.head.sha256!==expected)throw new BrowserStoreErrorV1("failed");
    return id;
   },signal);
  },
  rename:(id,name)=>store.rename(id,name),''')

if '--complete' in sys.argv:
    edit(shell,'browserLibraryV1, documentFileV1, storedDocumentFileV1,','browserLibraryV1, documentFileV1, linkedBrowserDocumentKeyV1, storedDocumentFileV1,')
    edit(shell,'''  function openCreatedBrowserDocumentV1(documentId: string): Promise<boolean> {
    return createdDocuments.open(documentId, async (key) => {
      const { library } = await browserSession(), entry = (await library.list()).find((row) => row.id === key);
      if (entry === undefined) return false;
      await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(key); await openBrowserDocumentV1(port, entry, signal); return key; });
      return true;
    });
  }''', '''  async function openCreatedBrowserDocumentV1(documentId: string): Promise<boolean> {
    const { library } = await browserSession(), entries = await library.list();
    const open = async (key: string) => {
      const entry = entries.find((row) => row.id === key);
      if (!entry) return false;
      await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => {
        await roleOf(key);
        await openBrowserDocumentV1(port, entry, signal, { expectedDocumentId: documentId });
        return key;
      });
      return true;
    };
    if (await createdDocuments.open(documentId, open)) return true;
    const key = linkedBrowserDocumentKeyV1(documentId);
    return key !== null && open(key);
  }''')
    edit(shell,'import { storeHeldDocumentV1, storeImportedDocumentV1 }','import { freeDocumentNameV1 } from "../../🏛️ShellHost/🗂️local-documents/🟦️.ts";\nimport { storeHeldDocumentV1, storeImportedDocumentV1 }')
    method='''  /** 📎️ Verifies the captured archive and keeps it under one atomic browser library publication. */
  async function keepVerifiedImportedProgramV1(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, signal: AbortSignal, verifyArchive: (archive: Uint8Array) => Promise<void>): Promise<string> {
    const schema = app.io?.artifactSchema;
    if (!schema || !handle.readAppDocumentArchive) throw new Error("browser-document.archive-port-unavailable");
    signal.throwIfAborted();
    const identity = await handle.readAppDocumentIdentity(instanceId), documentId = identity.parent_document_id;
    signal.throwIfAborted();
    if (documentId === null || identity.app_instance_id !== instanceId) throw new Error("browser-document.identity-unavailable");
    const { library } = await browserSession();
    const title = name === "" ? name : freeDocumentNameV1(name, await library.list());
    const archive = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive(instanceId, signal));
    signal.throwIfAborted();
    return library.keepLinkedArchive(title, schema, documentId, archive, async (id, custody) => {
      await verifyArchive(archive);
      signal.throwIfAborted();
      const lines = await archiveByteFileLinesV1(handle, app, instanceId, decodeDocumentArchiveBytes(archive), signal);
      const current = await handle.readAppDocumentIdentity(instanceId);
      signal.throwIfAborted();
      if (current.parent_document_id !== documentId || current.app_instance_id !== instanceId || current.base_revision !== identity.base_revision) throw new Error("browser-document.identity-mismatch");
      return keepBrowserImagesV1(archiveByteFileStoreV1(), id, lines, signal, undefined, undefined, tellMissingFileV1, custody);
    }, signal);
  }

'''
    target='  /** 💽️ Stores the open document as it is right now, over whatever its own writes have stored by then. */'
    edit(shell,target,method+target)
    edit(shell,'    keepImportedProgramV1,\n','    keepImportedProgramV1,\n    keepVerifiedImportedProgramV1,\n')

if '--test-overlay' in sys.argv:
    print(json.dumps({str(path):content for path,content in changes.items()},ensure_ascii=False))
else:
    for path,current in changes.items():
        print(''.join(difflib.unified_diff(path.read_text(encoding="utf-8").splitlines(keepends=True),current.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path))),end='')
