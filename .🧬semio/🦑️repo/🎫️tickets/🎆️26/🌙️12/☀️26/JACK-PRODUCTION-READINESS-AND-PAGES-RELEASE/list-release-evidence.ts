import {readdir} from "node:fs/promises";
import {join} from "node:path";
for(const dir of [import.meta.dirname,join(import.meta.dirname,"🗑️generated")])console.log(JSON.stringify({dir,files:(await readdir(dir)).filter(x=>/artifact|renderer|release|prereq|font|canvas|flow|wasm|receipt/i.test(x))}));
