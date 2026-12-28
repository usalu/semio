import {createHash} from "node:crypto";
import {closeSync,existsSync,linkSync,mkdirSync,openSync,readFileSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const root=process.cwd(),ticket=dirname(fileURLToPath(import.meta.url)),dir="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability",parent=join(root,dir,"🟦️.ts"),target=join(root,dir,"🔣️.json"),sha=bytes=>createHash("sha256").update(bytes).digest("hex"),expected="6ed6270fd60617a6f1f48159cf63448270bce07ce307eabd62601e16931d6178",parentHash="ee6432bf9a4b99fc57788a7a949356208c8dec3613933236cbf0c481fa3cfd2c";
const runs=["20261227T080859419Z-86506-8t6330","20261227T080859439Z-86507-oxco3l","20261227T080859447Z-86508-nxssiv"];
const rows=runs.map(run=>{const lines=readFileSync(join(root,".cache/f/runs",run,"output.log"),"utf8").split("\n"),answer=lines.map(line=>{try{return JSON.parse(line)}catch{return null}}).find(value=>value?.ok===true&&value?.verb==="read");if(!answer)throw Error(`Missing authenticated read: ${run}`);return answer.result.rows;});
const json=rows.map(peer=>peer.find(row=>row.path===`${dir}/🔣️.json`));
for(const row of json){const bytes=Buffer.from(row?.base64??"","base64");if(row?.sha256!==expected||row.bytes!==456||bytes.length!==456||sha(bytes)!==expected)throw Error("Peer JSON evidence differs");}
for(const peer of rows.slice(1)){const row=peer.find(item=>item.path===`${dir}/🟦️.ts`);if(row?.sha256!==parentHash||sha(Buffer.from(row.base64,"base64"))!==parentHash)throw Error("Peer parent differs");}
const bytes=Buffer.from(json[1].base64,"base64"),value=JSON.parse(bytes.toString("utf8"));
if(value.type!=="string"||value.const!=="semio.plugin-module-store.capability.v1"||value.definitions?.Acknowledgement?.const!==true)throw Error("Capability contract differs");
if(sha(readFileSync(parent))!==parentHash)throw Error("Live parent changed");
if(existsSync(target))throw Error("Destination already exists");
const output=join(ticket,"🗑️generated");mkdirSync(output,{recursive:true});writeFileSync(join(output,"ifc-capability-peers.json"),JSON.stringify({runs,rows},null,2)+"\n");
if(process.argv.includes("--write")){
 const stage=target+`.${process.pid}.stage`,fd=openSync(stage,"wx",0o644);let opened=true;
 try{writeFileSync(fd,bytes);closeSync(fd);opened=false;if(sha(readFileSync(parent))!==parentHash)throw Error("Live parent changed before publication");linkSync(stage,target);}finally{if(opened)closeSync(fd);try{unlinkSync(stage)}catch{}}
 if(sha(readFileSync(target))!==expected)throw Error("Published bytes differ");
}
console.log(JSON.stringify({runs,parentHash,sha256:expected,bytes:bytes.length,published:process.argv.includes("--write")}));
