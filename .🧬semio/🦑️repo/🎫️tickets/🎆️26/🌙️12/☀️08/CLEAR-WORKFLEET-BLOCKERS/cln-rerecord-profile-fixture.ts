/** 🎚️ Re-records the `renders` rows of the Rust profile fixture from the TypeScript profile policy (the source of truth): `bun cln-rerecord-profile-fixture.ts <checkout> [--write]` prints how many rows differ and which packages differ, and rewrites only the differing rows with --write. */
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root=process.argv[2]!,write=process.argv.includes("--write");
const dir=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile");
const api=await import(join(dir,"🟦️.ts")),render=Reflect.get(api,"renderCargoProfileConfigurationV1") as (request:unknown,owner:string,kind:string)=>{selectors:string[]};
const file=join(dir,"🧪️tests/🦀️rust/🧫️fixtures/🔣️.json"),text=readFileSync(file,"utf8"),data=JSON.parse(text);
let changed=0;const added=new Set<string>(),removed=new Set<string>();
for(const row of data.renders){
 if(!row.result.ok)continue;
 const fresh=render(row.request,row.owner,row.kind).selectors,old:string[]=row.result.ok.selectors;
 if(JSON.stringify(fresh)===JSON.stringify(old))continue;
 changed++;for(const s of fresh)if(!old.includes(s))added.add(s.replace(/\.opt-level=.*/u,""));for(const s of old)if(!fresh.includes(s))removed.add(s);
 row.result.ok.selectors=fresh;
}
console.log(JSON.stringify({changed,added:[...added],removed:[...removed]},null,1));
if(write&&changed)writeFileSync(file,JSON.stringify(data,null,text.startsWith("{\n ")?1:undefined)+"\n");
