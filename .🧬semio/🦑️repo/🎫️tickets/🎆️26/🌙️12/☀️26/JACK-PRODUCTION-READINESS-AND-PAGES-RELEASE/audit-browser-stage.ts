import {readdir,readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-tools/🟦️.ts";
const hash=(v:Buffer)=>createHash("sha256").update(v).digest("hex");
console.log(JSON.stringify({live:hash(await readFile(relative))}));
for(const name of await readdir(gen)){for(const base of [join(gen,name,"tree",relative),join(gen,name,"stage.json")]){try{const data=await readFile(base);console.log(JSON.stringify({name,path:base,sha256:hash(data),stage:base.endsWith("stage.json")?JSON.parse(data.toString()):undefined}));}catch{}}}
