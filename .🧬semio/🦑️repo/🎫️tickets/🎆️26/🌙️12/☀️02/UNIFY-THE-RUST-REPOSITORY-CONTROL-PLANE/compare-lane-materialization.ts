import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [owner,base,actor]=process.argv.slice(2);
const {snapshotUnmaterializedEntriesV1}=await import(pathToFileURL(owner!).href);
const hash=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
const manifest=join(base!,"repo.manifest.json"),pin=join(base!,"repo.lane.json"),metadata=readFileSync(manifest),pinDigest=hash(readFileSync(pin)),material=hash(metadata);
const entries=JSON.parse(metadata.toString()).entries;
let same:string|undefined;
for(const native of [false,true,true,false,false,true]){
 if(native)process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=actor!;else delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
 const started=performance.now(),missing=await snapshotUnmaterializedEntriesV1(join(base!,"repo"),entries),ms=performance.now()-started;
 const result=hash(JSON.stringify(missing));if(same!==undefined&&same!==result)throw Error("Materialization answers differ");same=result;
 if(hash(readFileSync(pin))!==pinDigest||hash(readFileSync(manifest))!==material)throw Error("Lane changed during comparison");
 console.log(JSON.stringify({native,ms,rows:Object.keys(entries).length,missing:missing.length,result,manifest:material,pin:pinDigest}));
}
