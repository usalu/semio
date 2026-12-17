import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {homedir} from "node:os";
import {basename,dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [destination,expectedReceipt,...extra]=process.argv.slice(2);
const installedOnly=destination==="--installed";
if(installedOnly?expectedReceipt!==undefined:!destination||!expectedReceipt||!/^[a-f0-9]{64}$/u.test(expectedReceipt)||extra.length)
 throw Error("Use --installed or supply the qualified private bundle and its exact receipt digest");
const workspace=await realpath(process.cwd());
const ticket=await realpath(dirname(fileURLToPath(import.meta.url)));
const moduleAt=(...parts:string[])=>pathToFileURL(join(workspace,...parts)).href;
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp";
const [{nativeRepoLayoutV1,nativeRepoExecutableEvidenceV1,verifiedInstalledNativeReleaseV1,verifyNativeReleaseReceiptV1},
 {checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1,requireCheckoutSnapshotRootV1}]=await Promise.all([
 import(moduleAt(owner,"📥️installation/✅️verification/🟨️.mjs")),
 import(moduleAt("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")),
]);
const generation=JSON.parse(await readFile(join(workspace,owner,"📥️installation/🧬️schema/🧬️generation.json"),"utf8")).$defs.Protocol.const;
const publication=JSON.parse(await readFile(join(workspace,owner,"🔨️build/📦️release/🔣️.json"),"utf8")).definitions.publication.const;
const sha=(data:Buffer)=>createHash("sha256").update(data).digest("hex");
const platform=process.platform,name=platform==="win32"?"repo.exe":"repo";
const layout=nativeRepoLayoutV1(platform,homedir(),process.env.LOCALAPPDATA??"");
const current=join(layout.root,generation.pointer);
const receiptPath=(directory:string)=>join(directory,publication.filename);
const facts=(release:any)=>({source:release.source,plan:release.plan,observation:release.observation,
 frontend:release.binary.sha256,dispatcher:release.dispatcher?.sha256??null});

async function installed(){
 for(let attempt=0;attempt<3;attempt++){
  const before=await readFile(current);
  const marker=JSON.parse(before.toString("utf8"));
  try{
   const selected=verifiedInstalledNativeReleaseV1(undefined);
   if(!selected)throw Error("The stable installation does not select a verified release");
   const dir=dirname(selected.executable),stored=await readFile(receiptPath(dir));
   const binary=await lstat(selected.executable);
   const publicEntry=nativeRepoExecutableEvidenceV1(layout.executable,()=>{},platform);
   const after=await readFile(current);
   if(!before.equals(after))continue;
   if(basename(dir)!==marker.generation||sha(stored)!==selected.releaseDigest||!binary.isFile())
    throw Error("Stable activation changed during verification");
   const release=verifyNativeReleaseReceiptV1(stored.toString("utf8"),platform,selected.digest,binary.size);
   return {generation:marker.generation,pointerSha256:sha(before),receipt:sha(stored),...facts(release),
    publicDigest:publicEntry.digest,qualifiedStablePair:release.dispatcher?.sha256===publicEntry.digest&&release.dispatcher?.bytes===publicEntry.bytes};
  }catch(error){
   if(before.equals(await readFile(current)))throw error;
  }
 }
 throw Error("Stable activation kept changing during observation");
}

async function sourceCut(source:string){
 const root=join(checkoutSnapshotBaseV1(workspace),source.slice(0,checkoutSnapshotProtocolV1().idCharacters));
 try{await lstat(root);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
 const cut=await requireCheckoutSnapshotRootV1(root,workspace);
 if(cut.digest!==source)throw Error("Retained cut does not match the release receipt");
 return {id:basename(root),...cut};
}

if(installedOnly){
 const stable=await installed(),cut=await sourceCut(stable.source);
 if(sha(await readFile(current))!==stable.pointerSha256)throw Error("Stable activation changed during source comparison");
 console.log(JSON.stringify({kind:"semio-installed-release-provenance",capturedAt:new Date().toISOString(),stable:{...stable,cut}}));
}else{
 const bundle=await realpath(destination!);
 if(dirname(dirname(bundle))!==join(ticket,"🗑️generated"))throw Error("Private release destination required");
 const raw=await readFile(receiptPath(bundle));
 if(sha(raw)!==expectedReceipt)throw Error("The qualified bundle changed before comparison");
 const privateBinary=nativeRepoExecutableEvidenceV1(join(bundle,name),()=>{},platform);
 const candidate=verifyNativeReleaseReceiptV1(raw.toString("utf8"),platform,privateBinary.digest,privateBinary.bytes);
 if(!candidate.dispatcher)throw Error("The qualified pair requires its independent dispatcher");
 const dispatcher=nativeRepoExecutableEvidenceV1(join(bundle,candidate.dispatcher.name),()=>{},platform);
 if(dispatcher.digest!==candidate.dispatcher.sha256||dispatcher.bytes!==candidate.dispatcher.bytes)
  throw Error("Private dispatcher changed before comparison");
 
 const stable=await installed();
 const [privateCut,stableCut]=await Promise.all([sourceCut(candidate.source),sourceCut(stable.source)]);
 if(sha(await readFile(current))!==stable.pointerSha256)throw Error("Stable activation changed during source comparison");
 console.log(JSON.stringify({kind:"semio-private-stable-provenance",capturedAt:new Date().toISOString(),
  private:{receipt:expectedReceipt,...facts(candidate),cut:privateCut},
  stable:{...stable,cut:stableCut},
  sourceOrdering:candidate.source===stable.source?"same-frozen-source":"ordering-unproven"}));
}
