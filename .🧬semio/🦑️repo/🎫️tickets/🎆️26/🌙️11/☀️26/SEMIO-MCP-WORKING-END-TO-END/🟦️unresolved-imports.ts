/** 🧭️ Prints the unresolved relative imports the sealed promotion would block on, over every TS/JS file under the given roots. */
import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,relative} from "node:path";
import {unresolvedImportRowsOfSnapshotV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
const root=process.cwd(),files:{path:string;base64:string}[]=[];
const walk=(dir:string):void=>{for(const name of readdirSync(dir)){if(name==="node_modules"||name.startsWith("."))continue;const p=join(dir,name),s=statSync(p);if(s.isDirectory())walk(p);else if(/\.(?:ts|tsx|mts|mjs|js)$/u.test(name)&&!/\/🧪️tests\//u.test(p))files.push({path:relative(root,p),base64:readFileSync(p).toString("base64")});}};
for(const r of process.argv.slice(2))walk(join(root,r));
for(const row of unresolvedImportRowsOfSnapshotV1(root,files,{...(await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts")).sealedPolicyV1,maximumBlockedRows:500}))console.log(row.path+":"+row.line+" "+row.message.split(" / ")[0]);
