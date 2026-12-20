import {meshCallV1,meshDirectoryV1,meshReadStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const [peer,...args]=process.argv.slice(2),directory=meshDirectoryV1(),origin=JSON.parse(readFileSync(join(directory,"origin.json"),"utf8")),row=meshReadStoreV1(origin.storeRoot).roster.find(item=>item.originId===peer);
const o=await meshCallV1({peer:row,verb:"shell",args,directory,timeoutSeconds:60});
console.log(JSON.stringify({status:o.status,error:o.error,answer:o.answer}).slice(0,3000));
