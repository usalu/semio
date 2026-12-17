import {createHash,randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,openSync,readSync,realpathSync,unlinkSync,writeFileSync,type BigIntStats} from "node:fs";
import {basename,dirname,join,posix,resolve} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {snapshotRequireLeaseV1} from "../🔒️lease/🟦️.ts";
import {snapshotOriginOfRootV1,snapshotReceiptFileOfLaneV1} from "../🧷️origin/🟨️.mjs";
import type {snapshotHoldCutV1} from "../🧊️frozen/🟦️.ts";
import {comparePhysicalSourceExtentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import extentSchema from "../🧊️frozen/🗺️extent/🔣️.json" with {type:"json"};
import suite from "../../🧩️units/🐹️go/🪆️suite-port/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import schema from "./🔣️.json" with {type:"json"};

const limits=schema.definitions.Limits.const,validate=compileJsonSchemaSubset(schema);
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const sameIdentity=(left:BigIntStats,right:BigIntStats|undefined)=>right?.dev===left.dev&&right.ino===left.ino;
const sameFile=(left:BigIntStats,right:BigIntStats|undefined)=>!!right?.isFile()&&right.nlink===1n
 &&sameIdentity(left,right)&&right.size===left.size&&right.ctimeNs===left.ctimeNs&&right.mtimeNs===left.mtimeNs;

function boundedBytes(path:string,maximum:number=limits.maximumReceiptBytes){
 const named=lstatSync(path,{bigint:true,throwIfNoEntry:false});
 if(!named?.isFile()||named.nlink!==1n||named.size>BigInt(maximum))return;
 const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{
  if(!sameFile(named,fstatSync(fd,{bigint:true})))return;
  const bytes=Buffer.alloc(Number(named.size));
  for(let offset=0;offset<bytes.length;){
   const count=readSync(fd,bytes,offset,bytes.length-offset,offset);
   if(count===0)return;
   offset+=count;
  }
  if(sameFile(named,fstatSync(fd,{bigint:true}))&&sameFile(named,lstatSync(path,{bigint:true,throwIfNoEntry:false})))return {bytes,named};
 }finally{closeSync(fd);}
}

export const snapshotGoGrantEnvironmentV1=limits.environment;

/** 🧭️ Selects the complete source of the exact launcher Go Original at the snapshot door. */
export function snapshotGoGrantSelectionV1(args:readonly string[]){
 const {task,module,taxonomy}=suite.definitions.Worker.const;
 if(args[0]!=="repo"||args[1]!=="run"||args[2]!==task
  ||args.length!==3&&(args.length!==4||args[3]!=="--exclude-dependencies"))return;
 const workspaceFiles=["go.work","go.work.sum"],ancestors:string[]=[];
 for(let parent=posix.dirname(module);parent!==".";parent=posix.dirname(parent))ancestors.push(parent);
 return {version:1,entries:[
  {path:module,kind:"directory",required:true},
  {path:posix.dirname(posix.dirname(module))+"/🧪️tests",kind:"directory",required:false},
  {path:"📋️project.json",kind:"file",required:true},
  {path:taxonomy,kind:"file",required:true},
  {path:"go.work",kind:"file",required:true},
  ...["go.work.sum",...ancestors.flatMap(parent=>workspaceFiles.map(file=>parent+"/"+file))].map(path=>({path,kind:"file",required:false})),
 ]};
}

type IssueRequest=Readonly<{base:string;lane:string;release:()=>void;receipt:string;held:ReturnType<typeof snapshotHoldCutV1>;selection:unknown;sourceDigest:string;origin:string;signal:AbortSignal}>;

/** 🪪️ Publishes one revocable Go grant inside its existing lane lease after verifying the exact receipt and source extent. */
export async function issueSnapshotGoGrantV1(request:IssueRequest){
 const {base,lane,release,receipt,held,selection,sourceDigest,signal}=request,suffix=policy.storage.lockSuffix;
 signal.throwIfAborted();
 if(!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(lane)||resolve(receipt)!==resolve(snapshotReceiptFileOfLaneV1(base,lane)))return;
 const physicalBase=realpathSync(base),root=join(physicalBase,lane),lock=join(physicalBase,lane+suffix),origin=realpathSync(request.origin);
 const lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false});
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock||realpathSync(root)!==root)return;
 const owner=snapshotRequireLeaseV1(release,base,lane,suffix);
 const document=boundedBytes(snapshotReceiptFileOfLaneV1(physicalBase,lane));
 const existing=document&&snapshotOriginOfRootV1(root,()=>document.bytes.toString("utf8"));
 if(!existing||existing.digest!==sourceDigest||realpathSync(existing.liveRoot)!==origin)return;
 const extent=await held.physicalExtent({base,lane,release},selection,existing.digest,signal);
 if(!extent)return;
 const holder=randomBytes(limits.holderBytes).toString("hex"),path=join(lock,limits.filenamePrefix+holder+limits.filenameSuffix);
 const projected=JSON.stringify({version:extent.version,binding:extent.binding,entries:extent.entries});
 const grant={version:1,holder,owner,lane,root,origin,sourceDigest,receiptDigest:digest(document!.bytes),
  manifestDigest:extent.binding.manifestDigest,extentDigest:digest(projected),extent:projected,
  lockIdentity:[String(lockFacts.dev),String(lockFacts.ino)]};
 if(path.length>256||validate.validate(grant).length)return;
 const check=()=>{
  signal.throwIfAborted();
  const active=snapshotRequireLeaseV1(release,base,lane,suffix);
  return active.generation===owner.generation&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))
   &&sameFile(document!.named,lstatSync(receipt,{bigint:true,throwIfNoEntry:false}));
 };
 if(!check())return;
 const handle=openSync(path,constants.O_CREAT|constants.O_EXCL|constants.O_WRONLY,0o600);
 let identity:BigIntStats|undefined,open=true;
 const close=()=>{
  if(!open)return;
  open=false;
  if(identity&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))&&sameIdentity(identity,lstatSync(path,{bigint:true,throwIfNoEntry:false})))unlinkSync(path);
 };
 try{
  try{identity=fstatSync(handle,{bigint:true});writeFileSync(handle,JSON.stringify(grant));}finally{closeSync(handle);}
  if(check())return Object.freeze({holder,path,close});
 }catch(error){close();throw error;}
 close();
}

type PublishedGrant=Readonly<{holder:string;root:string;origin:string;sourceDigest:string;receiptDigest:string;manifestDigest:string;extentDigest:string;extent:string;lockIdentity:readonly [string,string]}>;
const validateExtent=compileJsonSchemaSubset(extentSchema);

/** 👁️ Lends the exact published projection so the runner can recheck physical members after native planning. */
export function readSnapshotGoGrantV1(workspace:string,originalRoot:string,digestValue:string,holder:string,args:readonly string[],signal:AbortSignal){
 signal.throwIfAborted();
 if(!/^[a-f0-9]{32}$/u.test(holder))return;
 const selection=snapshotGoGrantSelectionV1(args);
 if(!selection)return;
 const root=realpathSync(workspace),origin=realpathSync(originalRoot),lane=basename(root),base=dirname(root);
 if(basename(base)!==policy.storage.directory)return;
 const lock=join(base,lane+policy.storage.lockSuffix),path=join(lock,limits.filenamePrefix+holder+limits.filenameSuffix);
 const lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false});
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock)return;
 const document=boundedBytes(path,limits.maximumGrantBytes);
 if(!document)return;
 const grant:PublishedGrant=JSON.parse(document.bytes.toString("utf8"));
 if(validate.validate(grant).length||grant.holder!==holder||grant.root!==root||grant.origin!==origin||grant.sourceDigest!==digestValue
  ||grant.lockIdentity[0]!==String(lockFacts.dev)||grant.lockIdentity[1]!==String(lockFacts.ino)||digest(grant.extent)!==grant.extentDigest)return;
 const projection:NonNullable<Awaited<ReturnType<ReturnType<typeof snapshotHoldCutV1>["extent"]>>>=JSON.parse(grant.extent);
 if(validateExtent.validate(projection).length||projection.binding.lane!==lane||projection.binding.manifestDigest!==grant.manifestDigest
  ||selection.entries.length!==projection.entries.length||selection.entries.some((entry,index)=>{
   const row=projection.entries[index];
   return !row||row.path!==entry.path||row.kind!==entry.kind||entry.required&&!row.present;
  }))return;
 const receiptPath=snapshotReceiptFileOfLaneV1(base,lane),receipt=boundedBytes(receiptPath);
 if(!receipt||digest(receipt.bytes)!==grant.receiptDigest)return;
 const requireOwner=()=>{
  signal.throwIfAborted();
  if(!sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))
   ||!sameFile(document.named,lstatSync(path,{bigint:true,throwIfNoEntry:false}))
   ||!sameFile(receipt.named,lstatSync(receiptPath,{bigint:true,throwIfNoEntry:false})))throw Error("Go build snapshot grant changed");
 };
 return Object.freeze({holder,digest:digestValue,verify:()=>comparePhysicalSourceExtentV1(root,root,projection.entries,signal,requireOwner)});
}
