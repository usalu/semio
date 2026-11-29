import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const.findings;
/** 💽️ The disk of one worker as the machine published it in `partitions.json`: the age of the reading, the free and total bytes of the volume, the bytes its fixed cache images allocate on it, the bytes of the local ticket output (`🗑️generated` folders of the checkout, never replicated) and the largest partition.
 * @see ../🧬️schema/🔣️.json `WorkerDisk` */
export type FleetWorkerDiskV1=Readonly<{ageSeconds:number;freeBytes:number;totalBytes:number;imagesBytes:number;ticketOutputBytes:number;largest:Readonly<{name:string;bytes:number}>|null}>;
/** 🚦️ How a reading is judged: `unknown` without one, `stale` when older than `workerDiskStaleSeconds`, then `critical` below `workerDiskCriticalBytes` free, `low` below `workerDiskLowBytes`, else `ok`. */
export type FleetWorkerDiskLevelV1="unknown"|"stale"|"ok"|"low"|"critical";

const count=(value:unknown):number=>typeof value==="number"&&Number.isFinite(value)&&value>=0?Math.floor(value):0;
const rows=(value:unknown):readonly Record<string,unknown>[]=>Array.isArray(value)?value.filter((row):row is Record<string,unknown> => typeof row==="object"&&row!==null):[];

/** 📖️ Turns the `partitions.json` record of a worker into its disk: images are the `fixed.*` backing entries of the partitions, ticket output the `🗑️generated` entries (of those the record lists) of the checkout partition; `null` when the record has no volume numbers. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function fleetWorkerDiskV1(record:unknown,nowMs:number):FleetWorkerDiskV1|null{
 if(typeof record!=="object"||record===null)return null;
 const body=record as Record<string,unknown>,volume=body.volume as Record<string,unknown>|undefined;
 if(typeof volume!=="object"||volume===null||typeof volume.freeBytes!=="number"||typeof volume.totalBytes!=="number"||typeof body.atMs!=="number")return null;
 let images=0,tickets=0,largest:{name:string;bytes:number}|null=null;
 for(const partition of rows(body.partitions)){
  const name=String(partition.name),bytes=count(partition.allocatedBytes);
  if(largest===null||bytes>largest.bytes)largest={name,bytes};
  for(const top of rows(partition.top)){
   const entry=String(top.path),size=count(top.allocatedBytes);
   if(/^fixed\./u.test(entry))images+=size;
   else if(/(^|\/)🗑️?generated$/u.test(entry.normalize("NFC"))&&name.startsWith("root/"))tickets+=size;
  }
 }
 return Object.freeze({ageSeconds:Math.max(0,Math.floor((nowMs-body.atMs)/1000)),freeBytes:count(volume.freeBytes),totalBytes:count(volume.totalBytes),imagesBytes:images,ticketOutputBytes:tickets,largest});
}

/** ⚖️ Judges a disk reading against the declared thresholds (`findings.workerDisk*` of the schema). Pure.
 * @see ./🧪️tests/🟦️.ts */
export function fleetWorkerDiskLevelV1(disk:FleetWorkerDiskV1|null|undefined,limits:Readonly<{workerDiskLowBytes:number;workerDiskCriticalBytes:number;workerDiskStaleSeconds:number}>=policy):FleetWorkerDiskLevelV1{
 if(disk===null||disk===undefined)return "unknown";
 if(disk.ageSeconds>limits.workerDiskStaleSeconds)return "stale";
 return disk.freeBytes<limits.workerDiskCriticalBytes?"critical":disk.freeBytes<limits.workerDiskLowBytes?"low":"ok";
}
