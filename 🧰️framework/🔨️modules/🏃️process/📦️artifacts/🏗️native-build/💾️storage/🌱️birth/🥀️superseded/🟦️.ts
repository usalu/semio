import{closeSync,fsyncSync,lstatSync,mkdirSync,openSync,renameSync,writeFileSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import{readNativeImageRetirementFileV1}from"../../📄️retirement-file/🟦️.ts";
import{readNativeImageMountDirectoryV1}from"../../🌐️platform/📋️contract/📂️mount/🟦️.ts";
import{bindNativeIdentitiesV1}from"../../🌐️platform/🥾️boot/🩹️recovery/📋️plan/🟦️.ts";
import{protocol as claimProtocol,readNativeCreatorClaimRecordsV1,type Identity,type NativeCreatorClaimRequestV1}from"../🧾️claim-records/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🥀️ The names, texts and limits of superseded creator claims; the sidecar of a child whose directory another birth replaced is moved aside, never its directory.
 * @see ./🧬️schema/🔣️.json */
export const SUPERSEDED_CLAIM_PROTOCOL_V1=Object.freeze({...claimProtocol,...schema.definitions.Protocol.const});
const P=SUPERSEDED_CLAIM_PROTOCOL_V1;

/** 🔎️ What the live directory says about the claim of one child: `current` (identities agree, or no sidecar), `superseded` (the directory was replaced and its live receipt names another underlying root, so another birth owns it) or `unproven` (it differs without such proof). */
export type NativeCreatorClaimVerdictV1=Readonly<{verdict:"current"}>|Readonly<{verdict:"superseded";allocation:string;directory:string;recorded:Readonly<{parent:Identity;directory:Identity;root:Identity}>;live:Readonly<{directory:Identity;mountDirectory:Identity}>}>|Readonly<{verdict:"unproven";allocation:string;directory:string;reason:string}>;

const identityOf=(path:string):Identity=>{const row=lstatSync(path,{bigint:true});return Object.freeze({dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)});};
const sidecarOf=(request:NativeCreatorClaimRequestV1)=>join(dirname(request.directory),P.filename+request.allocation+P.suffix);

/** 🧭️ Decides, without writing, whether the creator claim of `request` is superseded by another birth of the same directory name; the one detection every retirement and read site uses. */
export async function nativeCreatorClaimVerdictV1(request:NativeCreatorClaimRequestV1):Promise<NativeCreatorClaimVerdictV1>{
 const directory=request.directory,sidecar=sidecarOf(request);
 let text:string;
 try{text=new TextDecoder("utf-8",{fatal:true}).decode(readNativeImageRetirementFileV1(sidecar,P.maximumBytes).bytes);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return Object.freeze({verdict:"current"});throw error;}
 const last=readNativeCreatorClaimRecordsV1(text,request).at(-1);
 if(!last?.directory||!last.root)return Object.freeze({verdict:"current"});
 let parent:Identity,live:Identity;
 try{parent=identityOf(dirname(directory));live=identityOf(directory);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return Object.freeze({verdict:"unproven",allocation:request.allocation,directory,reason:"absent"});throw error;}
 if(bindNativeIdentitiesV1([last.parent,last.directory],[parent,live])!=="mismatch")return Object.freeze({verdict:"current"});
 if(bindNativeIdentitiesV1([last.parent],[parent])==="mismatch")return Object.freeze({verdict:"unproven",allocation:request.allocation,directory,reason:"parent"});
 let mountDirectory:Identity;
 try{mountDirectory=readNativeImageMountDirectoryV1(JSON.parse(readNativeImageRetirementFileV1(join(directory,"image.json"),4096).bytes.toString("utf8")).mountDirectory)as Identity;}catch{return Object.freeze({verdict:"unproven",allocation:request.allocation,directory,reason:"receipt"});}
 if(bindNativeIdentitiesV1([last.root],[mountDirectory])!=="mismatch")return Object.freeze({verdict:"unproven",allocation:request.allocation,directory,reason:"same-root"});
 return Object.freeze({verdict:"superseded",allocation:request.allocation,directory,recorded:Object.freeze({parent:last.parent,directory:last.directory,root:last.root}),live:Object.freeze({directory:live,mountDirectory})});
}

const sync=(path:string)=>{const fd=openSync(path,"r");try{fsyncSync(fd);}finally{closeSync(fd);}};

/** 🗄️ Moves only the stale sidecar of a superseded claim into the quarantine folder beside it, with a note of the evidence, under the caller's authority; the directory of the other birth is never touched, and anything but a freshly re-proved `superseded` verdict refuses. */
export async function quarantineSupersededNativeCreatorClaimV1(input:Readonly<{request:NativeCreatorClaimRequestV1;verdict:NativeCreatorClaimVerdictV1;authorize:()=>void;now?:()=>number}>):Promise<Readonly<{quarantine:string;note:string}>>{
 const{request,authorize}=input,verdict=input.verdict;
 authorize();
 if(verdict.verdict!=="superseded")throw Error("A proven superseded creator claim is required to quarantine it");
 const again=await nativeCreatorClaimVerdictV1(request);
 if(again.verdict!=="superseded"||JSON.stringify(again)!==JSON.stringify(verdict))throw Error("The superseded creator claim changed before its quarantine");
 authorize();
 const parent=dirname(request.directory),folder=join(parent,P.quarantineDirectory),target=join(folder,request.allocation+P.suffix),note=join(folder,request.allocation+P.noteSuffix);
 mkdirSync(folder,{recursive:true,mode:0o700});authorize();
 const body={version:1,allocation:request.allocation,directory:request.directory,verdict:"superseded",reason:"replaced",recorded:verdict.recorded,live:verdict.live,textKey:P.textKeys.stale,quarantinedMs:(input.now??Date.now)()};
 const staged=join(folder,"."+basename(note)+".tmp");writeFileSync(staged,JSON.stringify(body)+"\n",{mode:0o600,flag:"wx"});sync(staged);authorize();
 renameSync(staged,note);authorize();
 renameSync(sidecarOf(request),target);authorize();
 sync(folder);sync(parent);authorize();
 return Object.freeze({quarantine:target,note});
}
