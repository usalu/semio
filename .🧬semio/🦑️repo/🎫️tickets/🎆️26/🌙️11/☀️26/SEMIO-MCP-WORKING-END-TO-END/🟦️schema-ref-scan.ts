/** 🧭️ Lists every `schema.definitions.<path>` read in a code file that the module's sibling `🧬️schema/🔣️.json` does not define; usage: schema-ref-scan.ts <root>... */
import {Glob} from "bun";import {dirname,join} from "node:path";import {existsSync} from "node:fs";
for(const root of process.argv.slice(2))for await(const f of new Glob("**/*.{ts,mjs}").scan(root)){const p=join(root,f);if(p.includes("🧪️tests"))continue;const s=await Bun.file(p).text();if(!s.includes("schema.definitions."))continue;
 const sp=join(dirname(p),"🧬️schema/🔣️.json");if(!existsSync(sp)){continue;}let j:any;try{j=JSON.parse(await Bun.file(sp).text());}catch{console.log(`${p}: schema unparsable`);continue;}
 for(const m of s.matchAll(/schema\.definitions((?:\.[A-Za-z_$][\w$]*)+)/g)){const path=m[1].slice(1).split(".");let o=j.definitions,ok=true,i=0;for(;i<path.length;i++){if(o&&typeof o==="object"&&path[i] in o)o=o[path[i]];else{ok=!(o&&typeof o!=="object")&&!Array.isArray(o)?false:false;break;}}
  if(i<path.length&&!(Array.isArray(o)||typeof o!=="object"||i>=2&&["length","map","includes","some","every","filter","find","join"].includes(path[i])))console.log(`${p}: ${m[0]}`);}}
