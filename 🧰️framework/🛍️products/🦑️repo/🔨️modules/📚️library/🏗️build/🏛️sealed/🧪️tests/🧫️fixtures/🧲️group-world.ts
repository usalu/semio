import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1,type SealedPointerV1,type SealedPolicyV1}from"../../🟦️.ts";

/** 🧲️ A store of named entries whose snapshots, loaders, receipts and pointers are written by hand: two entries agree (their captures are coherent) when they were installed with the same `shared` hash for the one path both fingerprint.
 * @see ../🔀️partition/🛟️fallback.ts the pattern */
export function groupWorldV1(overrides:Partial<SealedPolicyV1>={},loader="loader"):Readonly<{root:string;policy:SealedPolicyV1;install:(name:string,label:string,shared:string,promotedAtMs?:number)=>SealedPointerV1;dispose:()=>void}>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"group-")),policy={...sealedPolicyV1,quietMilliseconds:0,...overrides};
 const install=(name:string,label:string,shared:string,promotedAtMs=1):SealedPointerV1=>{
  const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({version:1,root,entry:name,files:[{label}]}),digest=sealedHashV1(text),loaderHash=sealedHashV1(loader);
  const value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs,previous:[]},tree={files:[["shared",sealedHashV1(shared),"stamp"]],directories:[],listings:[],absent:[]};
  writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);
  writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree}));
  writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;
 };
 return Object.freeze({root,policy,install,dispose:()=>rmSync(root,{recursive:true,force:true})});
}
