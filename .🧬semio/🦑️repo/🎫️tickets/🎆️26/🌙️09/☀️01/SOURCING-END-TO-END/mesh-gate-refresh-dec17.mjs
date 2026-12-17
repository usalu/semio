import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const root=resolve(dirname(fileURLToPath(import.meta.url)),"../../../../../../..");
const replica=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica");
const source=join(replica,"🧷️sidecars/🕸️mesh"),entry=join(homedir(),"Library/Application Support/semio/fleet/entry"),installed=join(homedir(),"Library/Application Support/semio/fleet/mesh");
const sha=x=>createHash("sha256").update(x).digest("hex");

export function possibleCollectorsV1(text,ownPid){
 return text.split("\n").map(line=>/^\s*(\d+)\s+(.*)$/u.exec(line)).filter(Boolean).filter(match=>Number(match[1])!==ownPid&&((match[2].includes("/fleet/entry/gate/🟨️.mjs")&&/\bcollect\b/u.test(match[2]))||(match[2].includes("/fleet/mesh/mesh.mjs")&&/\b(?:collect|gate)\b/u.test(match[2])))).map(match=>Number(match[1]));
}

function collectors(){
 const result=spawnSync("/bin/ps",["-axo","pid=,command="],{encoding:"utf8",timeout:10000,maxBuffer:16*1024*1024});
 if(result.status!==0||result.error)throw Error("process census unavailable");
 return possibleCollectorsV1(result.stdout,process.pid);
}

async function main(){
 if(process.platform!=="darwin"||root!=="/Users/ueli/Documents/semio")throw Error("unexpected workspace or platform");
 const {gateClosureRowsV1}=await import(pathToFileURL(join(source,"🧩️gate-closure/🟨️.mjs")).href);
 const program=readFileSync(join(source,"🟨️.mjs"),"utf8"),schema=readFileSync(join(source,"🧬️schema/🔣️.json"),"utf8"),rows=gateClosureRowsV1(source,program),fingerprint=sha(JSON.stringify([program,schema,...rows.map(row=>[row.path,row.text])]));
 const expectedSchema=JSON.stringify(JSON.parse(schema),null,1)+"\n",expectedInstalled=program.replace('"./🧬️schema/🔣️.json"','"./mesh-schema.json"');
 const checks=[[join(entry,"gate/🟨️.mjs"),program],[join(entry,"gate/🧬️schema/🔣️.json"),schema],[join(installed,"mesh.mjs"),expectedInstalled],[join(installed,"mesh-schema.json"),expectedSchema],...rows.flatMap(row=>[[join(entry,"gate",row.path),row.text],[join(installed,row.path),row.text]])];
 const mismatches=()=>checks.filter(([file,expected])=>{try{return readFileSync(file,"utf8")!==expected;}catch{return true;}}).map(([file])=>file);
 const before=collectors();if(before.length)throw Error(`possible collector active: ${before.join(",")}`);
 if(!process.argv.includes("--apply")){console.log(JSON.stringify({action:"preflight",fingerprint,companions:rows.length,checked:checks.length,mismatch:mismatches(),collectors:before,race:"a collector can start after this census"}));return;}
 if(!process.argv.includes("--accept-collector-race"))throw Error("explicit acknowledgement of the non-exclusive collector window required");
 if(!process.argv.includes(`--sha256=${fingerprint}`))throw Error("reviewed source fingerprint required");
 const {refreshGateV1}=await import(pathToFileURL(join(replica,"🥾️entry/🟨️.mjs")).href);
 const again=collectors();if(again.length)throw Error(`possible collector active: ${again.join(",")}`);
 const result=refreshGateV1({from:join(replica,"🥾️entry"),entry});
 if(!["current","refreshed"].includes(result.action))throw Error(`refresh refused: ${JSON.stringify(result)}`);
 const actualRows=gateClosureRowsV1(source,readFileSync(join(source,"🟨️.mjs"),"utf8"));
 if(sha(JSON.stringify([readFileSync(join(source,"🟨️.mjs"),"utf8"),readFileSync(join(source,"🧬️schema/🔣️.json"),"utf8"),...actualRows.map(row=>[row.path,row.text])]))!==fingerprint)throw Error("source changed during refresh");
 const mismatch=mismatches();
 if(mismatch.length)throw Error(`published bytes differ: ${mismatch.join(", ")}`);
 const after=collectors();if(after.length)throw Error(`possible collector active after refresh: ${after.join(",")}`);
 console.log(JSON.stringify({action:result.action,fingerprint,checked:checks.length,collectors:after,race:"pre/post census cannot exclude an overlapping collector"}));
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url))main().catch(error=>{console.error(error.message);process.exitCode=1;});
