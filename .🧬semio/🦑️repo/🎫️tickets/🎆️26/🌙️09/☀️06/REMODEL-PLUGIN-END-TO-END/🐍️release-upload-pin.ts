/** 📌️ Releases the store pin of a parked fleet upload queue. Usage: bun <this file> <cas root> <pin holder> */
import {releaseCasPinsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📌️pins/🟦️.ts";

const [root,holder]=process.argv.slice(2);
if(!root||!holder)throw new Error("usage: <cas root> <pin holder>");
console.log(await releaseCasPinsV1(root,holder));
