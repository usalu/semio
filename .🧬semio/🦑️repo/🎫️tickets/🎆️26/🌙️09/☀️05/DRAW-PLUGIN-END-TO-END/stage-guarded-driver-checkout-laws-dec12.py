"""🧩 Harden the checkout owner used by the assembled guarded Draw driver."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
owner = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"
with zipfile.ZipFile(generated / "guarded-draw-driver-dec12.zip") as original:
    manifest = json.loads(original.read("stage.json"))
    sources = {path: original.read("tree/" + path) for path in manifest["bases"]}
assert hashlib.sha256(sources[owner]).hexdigest() == "7b0ef6caacf0e1a9e1a0af60088af9a16b8318daad8e6a51f0ae918e0b695b97"
body = sources[owner].decode()


def replace(old, updated):
    """✍️ Replace one exact fragment in the known assembled owner."""
    global body
    assert body.count(old) == 1, old
    body = body.replace(old, updated)


replace("    if(request.fileObserver){\n", "    if(request.fileObserver||privateSource){\n")
replace("signal,fileObserver:request.fileObserver(root)}).catch(",
        "signal,...request.fileObserver?{fileObserver:request.fileObserver(root)}:{}}).catch(")
replace("if(valid&&!sameSelection(retained?.selection,selection))await writeCheckoutRecordV1(join(root,protocol.receiptName),receipt);",
        "if(valid&&!sameSelection(retained?.selection,selection)){\n"
        "       if(privateSource)valid=false;else await writeCheckoutRecordV1(join(root,protocol.receiptName),receipt);\n"
        "      }")
replace("if(!request.fileObserver||!current.isDirectory()||retained&&retained.digest!==digest||await liveHoldersV1(base,id)>0)",
        "if(privateSource||!request.fileObserver||!current.isDirectory()||retained&&retained.digest!==digest||await liveHoldersV1(base,id)>0)")
replace("type PrivateSourceV1=Readonly<{root:string;edits:readonly GuardedEditV1[]}>;",
        "type PrivateSourceV1=Readonly<{root:string;edits:readonly GuardedEditV1[];portableNames:ReadonlyMap<string,string>}>;\n"
        "const portableCheckoutPathV1=(name:string)=>name.normalize(\"NFC\").toLowerCase();")
replace("   const replacement=new CheckoutRowTableV1();\n",
        "   const checkPortableAlias=(path:string)=>{\n"
        "    const requested=privateSource.portableNames.get(portableCheckoutPathV1(path));\n"
        "    if(requested!==undefined&&requested!==path)throw Error(\"Guarded edit aliases captured path: \"+path);\n"
        "   };\n"
        "   for(const directory of seenDirectories){signal.throwIfAborted();checkPortableAlias(posix(relative(source,directory)));}\n"
        "   const replacement=new CheckoutRowTableV1();\n")
replace("    const edit=edits.get(row.path);\n",
        "    checkPortableAlias(row.path);\n"
        "    const edit=edits.get(row.path);\n")

start = body.index(" const names=new Set<string>();", body.index("export async function withGuardedCheckoutEditsV1"))
end = body.index("\n  if(write.bytes!==null)", start) + 1
body = body[:start] + r''' const names=new Map<string,string>(),parents=new Map<string,string>();
 const retained=edits.map(write=>{
   const parts=write.path.split("/"),key=portableCheckoutPathV1(write.path);
   if(!write.path||write.path.length>256||names.has(key)
     ||parts.some(part=>!part||/[\\:\u0000-\u001f<>"|?*]|[. ]$/u.test(part)||/^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)/iu.test(part))
     ||(write.base!==null&&!/^[a-f0-9]{64}$/u.test(write.base))||(write.base===null&&write.bytes===null)||typeof write.executable!=="boolean")throw Error("Invalid guarded write");
   names.set(key,write.path);
   for(let index=1;index<parts.length;index++){
    const parent=parts.slice(0,index).join("/"),parentKey=portableCheckoutPathV1(parent);
    if(parents.has(parentKey)&&parents.get(parentKey)!==parent)throw Error("Overlapping guarded paths");
    parents.set(parentKey,parent);
   }
''' + body[end:]
replace(" return withIssuedResourceOperationV1(control,()=>withCheckoutSnapshotV1({...request,signal:control.signal,fresh:true,settle:false,afterCopy:undefined,fileObserver:undefined},async base=>{",
        " if([...names.keys()].some(key=>parents.has(key)))throw Error(\"Overlapping guarded paths\");\n"
        " const portableNames=new Map([...parents,...names]);\n"
        " const guarded={...request,signal:control.signal,fresh:true,step:undefined,owner:undefined,readOnly:true,settle:false as const,afterCopy:undefined,fileObserver:undefined};\n"
        " return withIssuedResourceOperationV1(control,()=>withCheckoutSnapshotV1(guarded,async base=>{")
replace("return withCheckoutSnapshotSourceV1({...request,signal:control.signal,fresh:true,settle:false,afterCopy:undefined,fileObserver:undefined},async candidate=>{await verify();return body(candidate,base);},{root:base.root,edits:retained});",
        "return withCheckoutSnapshotSourceV1(guarded,async candidate=>{\n"
        "    await verify();\n"
        "    const result=await body(candidate,base);\n"
        "    control.signal.throwIfAborted();\n"
        "    return result;\n"
        "   },{root:base.root,edits:retained,portableNames});")
assert "privateSource?:PrivateSourceV1" in body
sources[owner] = body.encode()

manifest.update(id="guarded-draw-driver-checkout-laws-r2-dec12", title="Verify Guarded Draw Driver Checkout Custody")
destination = generated / "guarded-draw-driver-checkout-laws-r2-dec12.zip"
(generated / "guarded-driver-owner-checked-r2-dec12.ts").write_bytes(sources[owner])
with zipfile.ZipFile(destination, "x") as archive:
    for path, data in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(),
                       **{"tree/" + path: source for path, source in sources.items()}}.items():
        archive.writestr(zipfile.ZipInfo(path), data, compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
