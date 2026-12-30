import {randomUUID} from "node:crypto";
import {processPidExistsV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import {existsSync,mkdirSync,renameSync,rmSync} from "node:fs";
import {isAbsolute,join,resolve} from "node:path";
import {isSqliteBusyV1,openSqliteSharedV1,retrySqliteBusyV1,withSqliteWriteV1,type SqliteBusyOptionsV1,type SqliteDatabaseV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import {sealedCopyOfForeignStoreV1,sealedStoreDirectoryV1,readSealedLoaderV1,readSealedReceiptV1,verifySealedSnapshotV1,sealedEntryOfV1,sealedSnapshotRootV1,sealedHashV1,sealedPointerOfV1,sealedPolicyV1,type SealedPointerV1,type SealedPolicyV1,type SealedTreeV1} from "../../🟦️.ts";
import {sealedTreesIncoherenceV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

export type PartitionGroupV1=Readonly<{version:1;door:SealedPointerV1;kernels:readonly SealedPointerV1[]}>;
/** 🧬️ Constructs a closed group of distinct authenticated entry identities. */
export function partitionGroupV1(door:SealedPointerV1,kernels:readonly SealedPointerV1[]):PartitionGroupV1{
 if(!sealedPointerOfV1(door)||kernels.length<1||kernels.length>16||kernels.some(value=>!sealedPointerOfV1(value))||new Set([door.entry,...kernels.map(value=>value.entry)]).size!==kernels.length+1)throw refuseBuildV1("invalid","sealed.distinct-bounded-sealed-partition-identities-required");
 return Object.freeze({version:1,door,kernels:Object.freeze([...kernels].sort((a,b)=>a.entry<b.entry?-1:a.entry>b.entry?1:0))});
}
/** 🌱️ Lists the exact snapshot and loader roots retained by a group. */
export function partitionReferencesV1(group:PartitionGroupV1):readonly Readonly<{entry:string;digest:string;loader:string}>[]{return [group.door,...group.kernels].map(({entry,digest,loader})=>({entry,digest,loader}));}
const parse=(text:string):PartitionGroupV1|undefined=>{try{const value=JSON.parse(text);if(!value||Object.keys(value).sort().join(",")!=="door,kernels,version"||value.version!==1||!Array.isArray(value.kernels))return;return partitionGroupV1(value.door,value.kernels);}catch{return;}};
const doorKeyV1=(door:SealedPointerV1)=>door.digest;
const quarantinedV1=(db:SqliteDatabaseV1,group:PartitionGroupV1)=>db.query<{door:string},[string]>("SELECT digest FROM quarantined WHERE digest=?").get(doorKeyV1(group.door))!==null;
const groupKey=(door:string,kernels:readonly string[])=>sealedHashV1(JSON.stringify([door,[...kernels].sort()]));
function database(root:string,policy:SealedPolicyV1){const dir=sealedStoreDirectoryV1(root,policy);mkdirSync(dir,{recursive:true});const file=join(dir,"partition.sqlite");try{return openStoreV1(file);}catch(error){if(!/malformed|not a database|disk image|corrupt|encrypted/iu.test(String((error as Error).message)))throw error;renameSync(file,file+".corrupt-"+Date.now());rmSync(file+"-wal",{force:true});rmSync(file+"-shm",{force:true});return openStoreV1(file);}}
/** 🧱️ Opens the partition store; a store a crash left unreadable is set aside by the caller and the groups are published again by the next promotion, which never trusts it. */
function openStoreV1(file:string){const db=openSqliteSharedV1(file);try{retrySqliteBusyV1(()=>db.exec("CREATE TABLE IF NOT EXISTS groups (id TEXT PRIMARY KEY, current TEXT NOT NULL, previous TEXT NOT NULL); CREATE TABLE IF NOT EXISTS pins (token TEXT PRIMARY KEY, pid INTEGER NOT NULL, value TEXT NOT NULL); CREATE TABLE IF NOT EXISTS quarantined (digest TEXT PRIMARY KEY, at INTEGER NOT NULL)"));return db;}catch(error){db.close();throw error;}}
function livePins(db:SqliteDatabaseV1):PartitionGroupV1[]{const groups:PartitionGroupV1[]=[];for(const row of db.query<{token:string;pid:number;value:string},[]>("SELECT token,pid,value FROM pins").all()){if(!Number.isSafeInteger(row.pid)||row.pid<=0)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-reader-process");if(!processPidExistsV1(row.pid)){db.run("DELETE FROM pins WHERE token=?",row.token);continue;}const group=parse(row.value);if(!group)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-reader");groups.push(group);}return groups;}
/** 🧭️ The capture root a group runs from: the root its door snapshot names (the checkout itself, or the source an isolated store only stages), else the store root. */
const groupSourceV1=(root:string,group:PartitionGroupV1,policy:SealedPolicyV1):string=>resolve(sealedSnapshotRootV1(sealedEntryOfV1(root,group.door.entry,policy).snapshot(group.door.digest))??root);
/** 🧭️ Whether every snapshot of a group names the capture root of its door: a group that mixes capture roots is foreign and is never handed out. */
const groupSingleSourceV1=(root:string,group:PartitionGroupV1,policy:SealedPolicyV1):boolean=>{const source=groupSourceV1(root,group,policy);return[group.door,...group.kernels].every(pointer=>{const named=sealedSnapshotRootV1(sealedEntryOfV1(root,pointer.entry,policy).snapshot(pointer.digest));return named===undefined||resolve(named)===source;});};
const groupMatchesSourceV1=(root:string,group:PartitionGroupV1,policy:SealedPolicyV1,source:string|undefined):boolean=>source===undefined||isAbsolute(source)&&sealedSnapshotRootV1(sealedEntryOfV1(root,group.door.entry,policy).snapshot(group.door.digest))!==undefined&&groupSourceV1(root,group,policy)===resolve(source)&&groupSingleSourceV1(root,group,policy);
const heldGroupV1=(root:string,text:string,policy:SealedPolicyV1):PartitionGroupV1|undefined=>{const group=parse(text);return group&&groupSingleSourceV1(root,group,policy)?group:undefined;};
/** 🔒️ Serializes group publication, reader registration and collection under one crash-released store lock. */
export function withPartitionStoreV1<T>(root:string,policy:SealedPolicyV1,body:(db:SqliteDatabaseV1)=>T,busy:SqliteBusyOptionsV1={}):T{const db=database(root,policy);try{return withSqliteWriteV1(db,()=>body(db),busy);}finally{db.close();}}
/** 🧯️ Why a group cannot be used here: the entry whose receipt, snapshot or loader is missing or built for another loader, or the entry whose capture disagrees with the first one and the first path they disagree on (a tree that moved between the captures of two entries). */
export type PartitionUnusableV1=Readonly<{kind:"receipt-missing"|"snapshot-missing"|"loader-missing"|"trees-incoherent";entry:string;path?:string}>;
/** 🧩️ Says why a group cannot be used here (`undefined` when every snapshot of it loads and all captures agree on the files they share). Pure over the store.
 * @see ../../🧪️tests/🔀️partition/🟦️.ts */
export function partitionUnusableV1(root:string,group:PartitionGroupV1,policy:SealedPolicyV1=sealedPolicyV1):PartitionUnusableV1|undefined{
 const trees:{entry:string;tree:SealedTreeV1}[]=[],source=groupSourceV1(root,group,policy);
 for(const pointer of[group.door,...group.kernels]){
  const entry=sealedEntryOfV1(root,pointer.entry,policy,source),receipt=readSealedReceiptV1(entry,pointer.digest);
  if(receipt===undefined||receipt.tree===null||receipt.loader!==pointer.loader)return{kind:"receipt-missing",entry:pointer.entry};
  if(!verifySealedSnapshotV1(entry,pointer))return{kind:"snapshot-missing",entry:pointer.entry};
  if(readSealedLoaderV1(entry,pointer)===undefined)return{kind:"loader-missing",entry:pointer.entry};
  trees.push({entry:pointer.entry,tree:receipt.tree});
 }
 for(const row of trees.slice(1)){const path=sealedTreesIncoherenceV1(trees[0]!.tree,row.tree);if(path!==undefined)return{kind:"trees-incoherent",entry:row.entry,path};}
 return undefined;
}
/** 🧩️ Tells whether every snapshot of a group loads here and all captures agree on the files they share. */
export const partitionUsableV1=(root:string,group:PartitionGroupV1,policy:SealedPolicyV1=sealedPolicyV1):boolean=>partitionUnusableV1(root,group,policy)===undefined;
const previousGroupsV1=(text:string):PartitionGroupV1[]=>{try{const list=JSON.parse(text);return Array.isArray(list)?list.flatMap(value=>{const group=parse(JSON.stringify(value));return group?[group]:[];}):[];}catch{return[];}};
/** 🛟️ The best usable group of a door among every stored group that covers all requested kernels or whose kernels are all requested kernels: a covering group first, then the newest. A launch may require its entry kernel in every fallback. */
function fallbackGroupV1(db:SqliteDatabaseV1,doorEntry:string,expected:readonly string[],root:string,policy:SealedPolicyV1,source?:string,requiredKernel?:string):PartitionGroupV1|undefined{
 const covers=(group:PartitionGroupV1)=>expected.every(entry=>group.kernels.some(value=>value.entry===entry)),groups=db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all().flatMap(row=>{const current=parse(row.current);return[...(current?[current]:[]),...previousGroupsV1(row.previous)];});
 return groups.filter(group=>group.door.entry===doorEntry&&(requiredKernel===undefined||group.kernels.some(value=>value.entry===requiredKernel))&&(covers(group)||group.kernels.every(value=>expected.includes(value.entry)))&&!quarantinedV1(db,group)&&groupMatchesSourceV1(root,group,policy,source)&&partitionUsableV1(root,group,policy)).sort((a,b)=>Number(covers(b))-Number(covers(a))||b.door.promotedAtMs-a.door.promotedAtMs)[0];
}
/** 🔎️ Names, for the refusal of an acquisition, why no group serves: the number of distinct groups of `doorEntry` examined (the candidate and every stored current and earlier group of the store) and the unusable members `<kind> <entry>` with the path on which two captures disagree, in order of first sight, without repeats and at most `partitionRefusalMembersV1`; `-` when no group exists to examine (a cold store whose promotion produced none). */
export function partitionRefusalFactsV1(db:SqliteDatabaseV1,root:string,doorEntry:string,candidate:PartitionGroupV1|undefined,policy:SealedPolicyV1,source?:string):Readonly<{examined:number;members:string}>{
 const stored=db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all().flatMap(row=>{const current=parse(row.current);return[...(current?[current]:[]),...previousGroupsV1(row.previous)];}),seen=new Set<string>(),groups=[...(candidate?[candidate]:[]),...stored].filter(group=>{const key=partitionGroupDigestV1(group);return group.door.entry===doorEntry&&!seen.has(key)&&!!seen.add(key);}),named=new Set<string>();
 for(const group of groups){const unusable=quarantinedV1(db,group)?{kind:"quarantined",entry:group.door.entry}:!groupMatchesSourceV1(root,group,policy,source)?{kind:"source-foreign",entry:group.door.entry}:partitionUnusableV1(root,group,policy);if(unusable!==undefined)named.add(`${unusable.kind} ${unusable.entry.split("/").slice(-2).join("/")}${"path" in unusable&&unusable.path!==undefined?` (${unusable.path.split("/").slice(-2).join("/")})`:""}`);}
 return Object.freeze({examined:groups.length,members:named.size?[...named].slice(0,partitionRefusalMembersV1).join("; "):"-"});
}
/** 🔎️ The most unusable members a refusal names. */
export const partitionRefusalMembersV1=8;
/** 🗂️ The identity, door digest and kernel entries of every group the store holds (current and earlier ones), the newest first; a pure read that verifies nothing (a holder pins a group with `repinPartitionGroupV1`, which does). */
export function partitionStoredV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):readonly Readonly<{digest:string;door:string;kernels:readonly string[];pointers:readonly Readonly<{entry:string;digest:string}>[]}>[]{
 const file=join(sealedStoreDirectoryV1(root,policy),"partition.sqlite");
 if(!existsSync(file))return[];
 let db:SqliteDatabaseV1;try{db=openSqliteSharedV1(file,{readonly:true});}catch(error){if(isSqliteBusyV1(error)||/unable to open|no such table|malformed|not a database/iu.test(String((error as Error).message)))return[];throw error;}
 try{
  const groups=db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all().flatMap(row=>{const current=parse(row.current);return[...(current?[current]:[]),...previousGroupsV1(row.previous)];}).sort((a,b)=>b.door.promotedAtMs-a.door.promotedAtMs),seen=new Set<string>();
  return groups.flatMap(group=>{const digest=partitionGroupDigestV1(group);return seen.has(digest)?[]:(seen.add(digest),[{digest,door:group.door.digest,kernels:group.kernels.map(value=>value.entry),pointers:[group.door,...group.kernels].map(value=>({entry:value.entry,digest:value.digest}))}]);});
 }catch(error){if(isSqliteBusyV1(error)||/no such table/iu.test(String((error as Error).message)))return[];throw error;}finally{db.close();}
}
/** 🪪️ Atomically publishes a coherent group and pins it for the caller; a failed candidate retains the last usable group: the current group of the same kernels, else an earlier group of them, else the best usable group of the same door that covers the kernels or is a subset of them (the kernels it lacks are answered in `missing`), so a promotion can fall back to a runnable sealed group. A fallback must contain the command's entry when `requiredKernel` is supplied. */
export function acquirePartitionGroupV1(root:string,doorEntry:string,kernelEntries:readonly string[],candidate:PartitionGroupV1|undefined,policy:SealedPolicyV1=sealedPolicyV1,source?:string,requiredKernel?:string):Readonly<{token:string;group:PartitionGroupV1;committed:boolean;missing:readonly string[]}>{
 const id=groupKey(doorEntry,kernelEntries),expected=[...kernelEntries].sort();
 return withPartitionStoreV1(root,policy,db=>{const row=db.query<{current:string;previous:string},[string]>("SELECT current,previous FROM groups WHERE id=?").get(id),old=row&&parse(row.current),matches=(group:PartitionGroupV1)=>group.door.entry===doorEntry&&(requiredKernel===undefined||expected.includes(requiredKernel))&&JSON.stringify(group.kernels.map(value=>value.entry).sort())===JSON.stringify(expected),next=candidate&&!sealedCopyOfForeignStoreV1(root,policy)&&matches(candidate)&&!quarantinedV1(db,candidate)&&groupMatchesSourceV1(root,candidate,policy,source)&&partitionUsableV1(root,candidate,policy)?candidate:undefined,earlier=row?previousGroupsV1(row.previous):[],group=next??[old,...earlier].find(value=>!!value&&matches(value)&&!quarantinedV1(db,value)&&groupMatchesSourceV1(root,value,policy,source)&&partitionUsableV1(root,value,policy))??fallbackGroupV1(db,doorEntry,expected,root,policy,source,requiredKernel);if(!group){const facts=partitionRefusalFactsV1(db,root,doorEntry,candidate,policy,source);throw refuseBuildV1("failed","sealed.no-usable-partition-group-named",{door:doorEntry.split("/").slice(-2).join("/"),examined:String(facts.examined),members:facts.members});}
  if(next){const count=db.query<{count:number},[]>("SELECT COUNT(*) AS count FROM groups").get()?.count??0;if(!row&&count>=schema.$defs.limits.const.groups)throw refuseBuildV1("invalid","sealed.sealed-partition-group-capacity-exceeded");const previous=old&&JSON.stringify(old)!==JSON.stringify(next)?[old,...(row?JSON.parse(row.previous):[])].slice(0,policy.keepPrevious):row?JSON.parse(row.previous):[];db.run("INSERT OR REPLACE INTO groups(id,current,previous) VALUES(?,?,?)",id,JSON.stringify(next),JSON.stringify(previous));}
  if(livePins(db).length>=schema.$defs.limits.const.readers)throw refuseBuildV1("invalid","sealed.sealed-partition-reader-capacity-exceeded");const token=randomUUID();db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)",token,process.pid,JSON.stringify(group));return Object.freeze({token,group,committed:next!==undefined,missing:Object.freeze(expected.filter(entry=>!group.kernels.some(value=>value.entry===entry)))});});
}
/** 🪪️ Whether `group` is what the next front door of its entries runs without publishing anything: the current published group of exactly these entries, not quarantined and usable here. Reads only the store.
 * @see ../../🪞️live-exact/🟦️.ts */
export function partitionPublishedV1(root:string,group:PartitionGroupV1,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const file=join(resolve(root),...policy.cacheDirectory.split("/"),"partition.sqlite");
 if(!existsSync(file))return false;
 const db=openSqliteSharedV1(file,{readonly:true});
 try{
  const row=db.query<{current:string},[string]>("SELECT current FROM groups WHERE id=?").get(groupKey(group.door.entry,group.kernels.map(value=>value.entry))),current=row?parse(row.current):undefined;
  return current!==undefined&&partitionGroupDigestV1(current)===partitionGroupDigestV1(group)&&!quarantinedV1(db,group)&&partitionUsableV1(root,group,policy);
 }finally{db.close();}
}
/** 🛟️ Whether a start can run a coherent group that covers its door and kernels without capturing anything: the current or an earlier group of exactly these entries, else a stored group of the same door that covers every requested kernel, that is usable here. A subset group does not serve (the kernels it lacks could not run).
 * @see ../../🧪️tests/🔀️partition/🟦️.ts */
export function partitionServesV1(root:string,doorEntry:string,kernelEntries:readonly string[],policy:SealedPolicyV1=sealedPolicyV1,source?:string):boolean{
 const id=groupKey(doorEntry,kernelEntries),expected=[...kernelEntries].sort(),covers=(group:PartitionGroupV1)=>group.door.entry===doorEntry&&expected.every(entry=>group.kernels.some(value=>value.entry===entry));
 return withPartitionStoreV1(root,policy,db=>{
  const row=db.query<{current:string;previous:string},[string]>("SELECT current,previous FROM groups WHERE id=?").get(id),own=row?[parse(row.current),...previousGroupsV1(row.previous)]:[];
  if(own.some(group=>!!group&&covers(group)&&groupMatchesSourceV1(root,group,policy,source)&&partitionUsableV1(root,group,policy)))return true;
  return db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all().flatMap(value=>[parse(value.current),...previousGroupsV1(value.previous)]).some(group=>!!group&&covers(group)&&groupMatchesSourceV1(root,group,policy,source)&&partitionUsableV1(root,group,policy));
 });
}
/** 🧪️ Pins a candidate group for its caller WITHOUT making it current: the snapshots and loaders of the group are retained (a collection never removes a pinned root) and a reader can run exactly this group, while the current group of the same entries stays as it is until a promotion commits the candidate (`acquirePartitionGroupV1`). `undefined` when the candidate is not usable here. */
export function pinPartitionCandidateV1(root:string,candidate:PartitionGroupV1,policy:SealedPolicyV1=sealedPolicyV1):string|undefined{
 if(!partitionUsableV1(root,candidate,policy))return undefined;
 return withPartitionStoreV1(root,policy,db=>{if(livePins(db).length>=schema.$defs.limits.const.readers)throw refuseBuildV1("invalid","sealed.sealed-partition-reader-capacity-exceeded");const token=randomUUID();db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)",token,process.pid,JSON.stringify(candidate));return token;});
}
/** 🫀️ The group of a pin whose owner still lives; the row of an owner that ended is removed on the spot, so a group is never handed out after the lease that kept its files ended (the next collection would remove them under the reader). */
function heldPin(db:SqliteDatabaseV1,root:string,token:string,policy:SealedPolicyV1):PartitionGroupV1|undefined{
 const row=db.query<{pid:number;value:string},[string]>("SELECT pid,value FROM pins WHERE token=?").get(token);
 if(!row)return undefined;
 if(!Number.isSafeInteger(row.pid)||row.pid<=0||!processPidExistsV1(row.pid)){db.run("DELETE FROM pins WHERE token=?",token);return undefined;}
 return heldGroupV1(root,row.value,policy);
}
/** 📖️ Resolves a reader's exact pinned group, never an independently moving entry pointer. A pure read of the write-ahead log (no write transaction, no schema statement, no cleanup), so a writer that holds the store never delays or fails it; a pin whose owner ended reads as gone and its row is removed by the next writer (`livePins`, `heldPin`). */
export function readPartitionPinV1(root:string,token:string,policy:SealedPolicyV1=sealedPolicyV1):PartitionGroupV1|undefined{
 const file=join(sealedStoreDirectoryV1(root,policy),"partition.sqlite");
 if(!existsSync(file))return undefined;
 let db:SqliteDatabaseV1;try{db=openSqliteSharedV1(file,{readonly:true});}catch(error){if(isSqliteBusyV1(error)||/unable to open|no such table|malformed|not a database/iu.test(String((error as Error).message)))return undefined;throw error;}
 try{const row=db.query<{pid:number;value:string},[string]>("SELECT pid,value FROM pins WHERE token=?").get(token);return row&&Number.isSafeInteger(row.pid)&&row.pid>0&&processPidExistsV1(row.pid)?heldGroupV1(root,row.value,policy):undefined;}catch(error){if(/no such table/iu.test(String((error as Error).message)))return undefined;throw error;}finally{db.close();}
}
/** 🏷️ The environment variable that names the exact group a pin was taken from, so a command whose pin is gone can restore the same group instead of any moving one. */
export const partitionDigestVariableV1="SEMIO_SEALED_PARTITION_DIGEST";
/** 🗺️ The variable that names the checkout whose store holds the pin a process inherited: the pin and its store are one fact, so a process that runs for another checkout (a source snapshot of the original) still resolves the pin where it was taken. */
export const partitionRootVariableV1="SEMIO_SEALED_PARTITION_ROOT";
/** 🗺️ The root of the store that holds the inherited pin: the one the environment names when it is an absolute path, else the fallback (the checkout the process works for). */
export const partitionRootOfV1=(fallback:string,environment:Readonly<Record<string,string|undefined>>):string=>{const named=environment[partitionRootVariableV1];return named&&isAbsolute(named)?named:fallback;};
/** 🔖️ The identity of a group: the digest of its ordered snapshot and loader roots, equal exactly when every snapshot and loader is the same. */
export const partitionGroupDigestV1=(group:PartitionGroupV1):string=>sealedHashV1(JSON.stringify(partitionReferencesV1(group)));
/** 🔁️ Pins again, for the caller, the exact group a lost pin named: only a group that is still current, previous or pinned and whose snapshots and loaders all still load here is restored, so the same-snapshot guarantee holds; otherwise nothing is pinned and the caller must fail.
 * @see ../../📥️execution/🟦️.ts the command that restores its pin */
export function repinPartitionGroupV1(root:string,digest:string,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{token:string;group:PartitionGroupV1}>|undefined{
 return withPartitionStoreV1(root,policy,db=>{
  const live=livePins(db),groups:PartitionGroupV1[]=[];
  for(const row of db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all()){const current=parse(row.current);if(current)groups.push(current);try{for(const value of JSON.parse(row.previous)){const group=parse(JSON.stringify(value));if(group)groups.push(group);}}catch{}}
  const group=[...groups,...live].find(value=>partitionGroupDigestV1(value)===digest);
  if(!group||live.length>=schema.$defs.limits.const.readers||!partitionUsableV1(root,group,policy))return undefined;
  const token=randomUUID();db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)",token,process.pid,JSON.stringify(group));return Object.freeze({token,group});
 });
}
/** 🫴️ Registers the receiving process before the sender may release its own pin. */
export function adoptPartitionPinV1(root:string,token:string,policy:SealedPolicyV1=sealedPolicyV1):string{return withPartitionStoreV1(root,policy,db=>{const group=heldPin(db,root,token,policy);if(!group)throw refuseBuildV1("failed","sealed.original-sealed-partition-reader-is-unavailable");if(livePins(db).length>=schema.$defs.limits.const.readers)throw refuseBuildV1("invalid","sealed.sealed-partition-reader-capacity-exceeded");const adopted=randomUUID();db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)",adopted,process.pid,JSON.stringify(group));return adopted;});}
/** 📤️ Releases the caller's reader pin after the sealed child exits: contention is retried within the deadline; when the store stays busy the pin is left to the reaper (a pin whose process ended is removed by the next reader or collection) and `false` is returned, so a finished command is never aborted by its own cleanup. */
export function releasePartitionPinV1(root:string,token:string,policy:SealedPolicyV1=sealedPolicyV1,busy:SqliteBusyOptionsV1={}):boolean{try{withPartitionStoreV1(root,policy,db=>{db.run("DELETE FROM pins WHERE token=?",token);},busy);return true;}catch(error){if(isSqliteBusyV1(error))return false;throw error;}}
/** 🧯️ Quarantines the door of a group the caller owns and found failing: the pin `token` must be held by this process and name the group of `digest`, else nothing changes and `false` answers. The door (by its snapshot digest) is excluded from every later admission, as a candidate, as the current or an earlier group and as a fallback, and withdrawn from the stored groups of every id; readers that already hold a pin keep their snapshots, and unrelated groups stay. At most `quarantined` doors are remembered, the oldest first forgotten.
 * @see ../../🧪️tests/🔀️partition/🛟️fallback.ts */
export function quarantineOwnedPartitionV1(root:string,token:string,digest:string,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 return withPartitionStoreV1(root,policy,db=>{
  const owned=db.query<{value:string},[string,number]>("SELECT value FROM pins WHERE token=? AND pid=?").get(token,process.pid),group=owned&&parse(owned.value);
  if(!group||partitionGroupDigestV1(group)!==digest)return false;
  db.run("INSERT OR REPLACE INTO quarantined(digest,at) VALUES(?,?)",doorKeyV1(group.door),Date.now());
  db.run("DELETE FROM quarantined WHERE digest NOT IN (SELECT digest FROM quarantined ORDER BY at DESC, rowid DESC LIMIT ?)",schema.$defs.limits.const.quarantines);
  for(const row of db.query<{id:string;current:string;previous:string},[]>("SELECT id,current,previous FROM groups").all()){
   const current=parse(row.current);
   if(!current)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-group");
   const groups=[current,...previousGroupsV1(row.previous)];
   const [next,...previous]=groups.filter(value=>doorKeyV1(value.door)!==doorKeyV1(group.door));
   if(next===current&&previous.length===groups.length-1)continue;
   if(next)db.run("UPDATE groups SET current=?,previous=? WHERE id=?",JSON.stringify(next),JSON.stringify(previous),row.id);
   else db.run("DELETE FROM groups WHERE id=?",row.id);
  }
  return true;
 });
}
/** 🧹️ Holds publication and reader admission while the caller collects every protected root. */
export function withPartitionRootsV1<T>(root:string,policy:SealedPolicyV1,body:(roots:readonly Readonly<{entry:string;digest:string;loader:string}>[])=>T):T{return withPartitionStoreV1(root,policy,db=>{const groups:PartitionGroupV1[]=[];for(const row of db.query<{current:string;previous:string},[]>("SELECT current,previous FROM groups").all()){const current=parse(row.current);if(!current)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-group");groups.push(current);const previous=JSON.parse(row.previous);if(!Array.isArray(previous)||previous.length>policy.keepPrevious)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-history");for(const value of previous){const group=parse(JSON.stringify(value));if(!group)throw refuseBuildV1("failed","sealed.corrupt-sealed-partition-history");groups.push(group);}}
 groups.push(...livePins(db));
 return body(groups.flatMap(partitionReferencesV1));});}
