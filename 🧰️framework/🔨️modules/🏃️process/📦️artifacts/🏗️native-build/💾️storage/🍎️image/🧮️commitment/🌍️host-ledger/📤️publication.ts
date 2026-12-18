import {lstatSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../🔒️leases/🟦️.ts";
import {createNativeDirectoryGrowFilesV1} from "../../../📁️directory/📈️grow/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../📄️retirement-file/🟦️.ts";
import {hostCommitmentChargeBytesV1,projectHostCommitmentJournalV1,requireHostCommitmentRoomV1,type HostCommitmentCapacityV1,type HostCommitmentEventV1,type HostCommitmentJournalV1,type HostCommitmentStateV1} from "./🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Publication.const;

/** 🔑️ Binds an APFS container to its one exclusive account-owned ledger resource. */
export function hostCommitmentLedgerResourceV1(containerUuid:string):string{
 projectHostCommitmentJournalV1({version:1,containerUuid,events:[]},containerUuid);
 return protocol.resourcePrefix+containerUuid;
}

function privateDirectory(directory:string):string{
 const row=lstatSync(directory,{bigint:true});
 if(resolve(directory)!==directory||realpathSync(directory)!==directory||!row.isDirectory()||row.isSymbolicLink()||row.uid!==BigInt(process.getuid?.()??-1)||(row.mode&0o777n)!==0o700n)throw Error("Canonical private APFS commitment directory required");
 return [row.dev,row.ino].join(":");
}

function privateSnapshot(path:string):ReturnType<typeof readNativeImageRetirementFileV1>|undefined{
 const row=lstatSync(path,{throwIfNoEntry:false});
 if(row===undefined)return undefined;
 if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1||row.uid!==process.getuid?.()||(row.mode&0o777)!==0o600)throw Error("Original private APFS commitment record required");
 return readNativeImageRetirementFileV1(path,protocol.maximumBytes);
}

/** 📖️ Reads one exact private journal under its retained exclusive account writer. */
export function readHostCommitmentJournalV1(input:Readonly<{directory:string;containerUuid:string;writer:ResourceLeaseWriterProofV1;control:ResourceLeaseControl}>):HostCommitmentStateV1{
 const {directory,containerUuid,writer,control}=input,resource=hostCommitmentLedgerResourceV1(containerUuid),binding={directory,resource,path:resourceLeasePathV1(directory,resource)};
 requireResourceLeaseWriterProofV1(writer,binding,control);
 const identity=privateDirectory(directory),path=join(directory,containerUuid+protocol.snapshotSuffix),snapshot=privateSnapshot(path),journal:HostCommitmentJournalV1=snapshot?JSON.parse(snapshot.bytes.toString("utf8")):{version:1,containerUuid,events:[]};
 const state=projectHostCommitmentJournalV1(journal,containerUuid);
 requireResourceLeaseWriterProofV1(writer,binding,control);
 if(privateDirectory(directory)!==identity||privateSnapshot(path)?.stamp!==snapshot?.stamp)throw Error("Original APFS commitment snapshot changed");
 return state;
}

/** 💾️ Appends one authorized event under the original exclusive writer and makes rename the only publication point. */
export function appendHostCommitmentJournalV1(input:Readonly<{directory:string;containerUuid:string;writer:ResourceLeaseWriterProofV1;control:ResourceLeaseControl;event:HostCommitmentEventV1;measure?:()=>HostCommitmentCapacityV1}>):HostCommitmentStateV1{
 const {directory,containerUuid,writer,control,event}=input,resource=hostCommitmentLedgerResourceV1(containerUuid);
 const binding={directory,resource,path:resourceLeasePathV1(directory,resource)};
 requireResourceLeaseWriterProofV1(writer,binding,control);
 const identity=privateDirectory(directory);
 const recheck=()=>{requireResourceLeaseWriterProofV1(writer,binding,control);if(privateDirectory(directory)!==identity)throw Error("Original APFS commitment directory changed");};
 const path=join(directory,containerUuid+protocol.snapshotSuffix),stage=path+protocol.stageSuffix,files=createNativeDirectoryGrowFilesV1(),held=privateSnapshot(path);
 const original:HostCommitmentJournalV1=held?JSON.parse(held.bytes.toString("utf8")):{version:1,containerUuid,events:[]};
 const existing=projectHostCommitmentJournalV1(original,containerUuid);
 if(event.type==="reserved"){
  if(!input.measure)throw Error("Actual APFS host capacity sample required before reservation");
  recheck();requireHostCommitmentRoomV1(existing,input.measure(),hostCommitmentChargeBytesV1(event.bytes));
 }
 const next={...original,events:[...original.events,event]},state=projectHostCommitmentJournalV1(next,containerUuid),bytes=Buffer.from(JSON.stringify(next)+"\n");
 if(bytes.length>protocol.maximumBytes)throw Error("Finite APFS commitment journal required");
 recheck();
 if(privateSnapshot(stage)!==undefined){recheck();files.remove(stage);files.flush(directory);}
 files.create(stage,bytes);
 const staged=privateSnapshot(stage),current=privateSnapshot(path);
 if(!staged?.bytes.equals(bytes)||current?.stamp!==held?.stamp)throw Error("Original APFS commitment snapshot changed");
 recheck();files.rename(stage,path);files.flush(directory);
 if(!privateSnapshot(path)?.bytes.equals(bytes))throw Error("Recorded APFS commitment did not durably publish");
 recheck();
 return state;
}
