"""🛡️ Guard the exact checkout snapshot capture and compact row-table changes."""

import hashlib
import json
import zipfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
owner = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/"
bases = {
    owner + "🟦️.ts": "4221171f03b5df2170f05dc3dba03a24a8b1ffa9302bc804a2841b06344abd29",
    owner + "📦️row-table/🟦️.ts": "7b89d8e4a3dcf7cf0ca7149d8bf30098ea551595581554d6416c422a6ac9e4e7",
}
sources = {}
with zipfile.ZipFile(generated / "draw-cut-and-window-peer-dec12.zip") as capture:
    evidence = json.loads(capture.read("manifest.json"))
    heads = evidence["entries"].copy()
    for row in sorted(evidence["matches"], key=lambda item: item["hlc"]):
        heads[row["path"]] = row
    for name, base in bases.items():
        assert heads[name]["sha256"] == base
        original = capture.read("peer/" + base)
        assert hashlib.sha256(original).hexdigest() == base
        sources[name] = original.decode()


def insert(name, before, after):
    """✍️ Replace one exact fragment in a guarded donor."""
    assert sources[name].count(before) == 1, before
    sources[name] = sources[name].replace(before, after)


root = owner + "🟦️.ts"
table = owner + "📦️row-table/🟦️.ts"
insert(table, " bytesAt(index:number):number{return this.sizes[index]!;}\n",
       " bytesAt(index:number):number{return this.sizes[index]!;}\n targetAt(index:number):string|undefined{return this.targets.get(index);}\n")
declaration = "async function captureCheckoutSnapshotOwnedV1(request:CheckoutSnapshotRequestV1,holder:string,registered:(id:string)=>void):Promise<CheckoutSnapshotV1>{"
insert(root, declaration, (ticket / "guarded-checkout-capture-source-dec12.ts").read_text() + "\n"
       + declaration.replace("=>void):", "=>void,patch?:CheckoutPatchV1):"))
insert(root, "const {table,seenDirectories,attempts}=await(async()=>{",
       "const {table:capturedTable,seenDirectories:capturedDirectories,attempts}=await(async()=>{")
insert(root, "  stagedLeaves.clear();stagedDirectories.clear();createdDirectories.clear();\n",
       "  stagedLeaves.clear();stagedDirectories.clear();createdDirectories.clear();\n"
       "  const seenDirectories=[...capturedDirectories];\n"
       "  const table=patch?await applyCapturedCheckoutPatchV1(stage,origin,capturedTable,seenDirectories,patch,signal):capturedTable;\n")
insert(root, "    if(request.fileObserver){\n", "    if(request.fileObserver||patch){\n")
insert(root, "signal,fileObserver:request.fileObserver(root)}).catch(",
       "signal,...request.fileObserver?{fileObserver:request.fileObserver(root)}:{}}).catch(")
insert(root, "if(valid&&!sameSelection(retained?.selection,selection))await writeCheckoutRecordV1(join(root,protocol.receiptName),receipt);",
       "if(valid&&!sameSelection(retained?.selection,selection)){\n"
       "      if(patch)valid=false;else await writeCheckoutRecordV1(join(root,protocol.receiptName),receipt);\n"
       "     }")
insert(root, "if(!request.fileObserver||!current.isDirectory()||retained&&retained.digest!==digest||await liveHoldersV1(base,id)>0)",
       "if(patch||!request.fileObserver||!current.isDirectory()||retained&&retained.digest!==digest||await liveHoldersV1(base,id)>0)")
scoped = "export async function withCheckoutSnapshotV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{"
insert(root, scoped, scoped + "\n return withCapturedCheckoutGenerationV1(request,body);\n}\n\n"
       "async function withCapturedCheckoutGenerationV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>,patch?:CheckoutPatchV1):Promise<T>{")
insert(root, "ids.set(id,{dev:facts.dev,ino:facts.ino});});",
       "ids.set(id,{dev:facts.dev,ino:facts.ino});},patch);")

identity = "guarded-checkout-capture-r6-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Seal Checked Draw Changes in an Immutable Checkout Capture", bases=bases, deletes=[])
destination = generated / f"{identity}.zip"
for name, label in ((root, "checkout"), (table, "rows")):
    (generated / f"guarded-{label}-r6-dec12.ts").write_text(sources[name])
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in {"stage.json": json.dumps(manifest, ensure_ascii=False),
                         **{"tree/" + name: body for name, body in sources.items()}}.items():
        stage.writestr(zipfile.ZipInfo(member), data.encode(), compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
