import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join} from "node:path";
const p="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts",stage=await Bun.file(join(import.meta.dirname,"🗑️generated/lb/stage.json")).json();
console.log(JSON.stringify({lbStagesDecision:await Bun.file(join(import.meta.dirname,"🗑️generated/lb/tree",p)).exists()}));
for(const [name,path] of [["live",p],["pool",join("/Users/ueli/.l/3f08/pool-0",p)]] as const){const b=await readFile(path),lines=b.toString().split("\n"),definitions=lines.flatMap((line,i)=>/export function describeHostHolderCommandV1/u.test(line)?[i+1]:[]);console.log(JSON.stringify({name,sha256:createHash("sha256").update(b).digest("hex"),definitions,lbBase:stage.bases[p],lbDelete:stage.deletes.includes(p)}));}
