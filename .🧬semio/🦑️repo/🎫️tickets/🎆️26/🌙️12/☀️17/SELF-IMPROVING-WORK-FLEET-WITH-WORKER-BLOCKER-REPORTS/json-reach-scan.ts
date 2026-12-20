import {readdirSync,statSync} from "node:fs";
import {join,relative} from "node:path";
import {landJsonReachV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧾️json-reach/🟦️.ts";
const root=process.cwd()+"/🧰️framework";
const walk=(d:string):string[]=>readdirSync(d).flatMap(n=>{const p=join(d,n);if(["node_modules",".cache","target",".git"].includes(n))return [];let s;try{s=statSync(p);}catch{return [];}return s.isDirectory()?walk(p):/\.(?:ts|mjs)$/u.test(n)?[p]:[];});
const files=walk(root).map(f=>relative(process.cwd(),f));
const rows=landJsonReachV1(process.cwd(),files).filter(r=>!/🧪️tests|🧫️fixtures/u.test(r.file));
console.log(JSON.stringify(rows,null,1),"\nTOTAL",rows.length,"files",files.length);
