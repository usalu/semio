import {meshAdoptStreamV1,meshCallV1,meshDirectoryV1,meshReadStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const [peer,seal,digest]=process.argv.slice(2),directory=meshDirectoryV1(),origin=JSON.parse(readFileSync(join(directory,"origin.json"),"utf8")),row=meshReadStoreV1(origin.storeRoot).roster.find(item=>item.originId===peer);
if(row===undefined){process.stdout.write(`${JSON.stringify({ok:false,error:"not in the roster"})}\n`);process.exit(2);}
const stream=stdin=>{(async()=>{for(const chunk of meshAdoptStreamV1(join(seal,digest))){if(!stdin.write(chunk))await new Promise(done=>stdin.once("drain",done));}stdin.end();})().catch(()=>stdin.end());};
const outcome=await meshCallV1({peer:row,verb:"adopt",args:[digest],directory,stdin:stream,timeoutSeconds:600});
process.stdout.write(`${JSON.stringify({peer,status:outcome.status,answer:outcome.answer??null,error:outcome.error})}\n`);
process.exit(outcome.status);
