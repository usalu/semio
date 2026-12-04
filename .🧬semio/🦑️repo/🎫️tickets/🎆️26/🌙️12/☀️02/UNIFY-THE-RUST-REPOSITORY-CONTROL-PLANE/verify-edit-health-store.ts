import {pathToFileURL} from "node:url";
import {resolve} from "node:path";

const [modulePath,store]=process.argv.slice(2);
if(!modulePath||!store)throw Error("Expected the edit-health module and a configured store");
const {readEditHealthV1}=await import(pathToFileURL(resolve(modulePath)).href);
const started=performance.now();
const records=await readEditHealthV1(store);
console.log(JSON.stringify({records:records.length,milliseconds:performance.now()-started}));
