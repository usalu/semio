/** 🧽️ Forgets every crate of one unit-cache root through the supported `forget` operator command; the store then frees the objects no other holder names. Usage: bun forget-unit-root.ts <root> */
import {readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {manageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts";
const root=resolve(process.argv[2]!),crates=new Set<string>();
for(const kind of ["e","r"])for(const file of readdirSync(join(root,kind),{recursive:true,encoding:"utf8"}))try{const row=JSON.parse(readFileSync(join(root,kind,file),"utf8"));if(typeof row.crate==="string"&&row.crate!=="-")crates.add(row.crate);}catch{}
let entries=0,done=0;
for(const crate of crates){entries+=((await manageV1(["forget","--root",root,"--crate",crate])) as {entries:number}).entries;if(++done%50===0||done===crates.size)console.log(`${done} of ${crates.size} crates, ${entries} entries forgotten`);}
