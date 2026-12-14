import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-entity-link-delta";
const old="f0cd13d14163d5d43e0ff408e343848c694d28d85ae84f5c231ef3a8470e1d83",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"hosted-stdio-ifc4-typed-link-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
let donor=await readFile(join(g,"ifc4-issued-entity-linker-donor.rs"),"utf8");donor=donor.slice(donor.indexOf("\n")+1);
const a="/// 🧵️ The mounted model export.";if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,donor+"\n"+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
