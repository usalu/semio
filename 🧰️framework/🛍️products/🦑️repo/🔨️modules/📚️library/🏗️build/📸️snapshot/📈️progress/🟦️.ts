import schema from "./🔣️.json" with {type:"json"};

export const snapshotProgressProtocolV1=schema.definitions.Protocol.const;
export type SnapshotProgressV1=(settled:number)=>void;

/** 📈️ Publishes observed source work in bounded batches while the approved capture is running. */
export function createSnapshotProgressV1(write:(line:string)=>void,now:()=>number=()=>performance.now()):SnapshotProgressV1{
 const policy=snapshotProgressProtocolV1,version=schema.definitions.Record.properties.version.const;
 let completed=0,published=0,lastAt=Number.NEGATIVE_INFINITY;
 return settled=>{
  if(!Number.isSafeInteger(settled)||settled<=0||!Number.isSafeInteger(completed+settled))return;
  completed+=settled;
  if(completed-published<policy.operationBatch)return;
  const at=now();
  if(at-lastAt<policy.minimumPublicationMilliseconds)return;
  write(policy.prefix+JSON.stringify({version,completed}));
  published=completed;lastAt=at;
 };
}

/** 📬️ Accepts only complete bounded records that advance the active command's observed source work. */
export function observeSnapshotProgressV1(lines:readonly string[],previous:number):number{
 const policy=snapshotProgressProtocolV1,version=schema.definitions.Record.properties.version.const;
 for(const line of lines){
  if(!line.startsWith(policy.prefix)||Buffer.byteLength(line)>policy.maximumLineBytes)continue;
  let value:unknown;
  try{value=JSON.parse(line.slice(policy.prefix.length));}catch{continue;}
  if(value===null||typeof value!=="object"||Object.keys(value).length!==2||!("version" in value)||value.version!==version||!("completed" in value))continue;
  const completed=value.completed;
  if(typeof completed==="number"&&Number.isSafeInteger(completed)&&completed>previous&&
   line===policy.prefix+JSON.stringify({version,completed}))previous=completed;
 }
 return previous;
}
