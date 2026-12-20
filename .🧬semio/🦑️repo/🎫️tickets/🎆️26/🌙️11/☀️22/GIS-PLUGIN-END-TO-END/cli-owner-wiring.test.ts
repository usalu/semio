import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
import rows from "./cli-owner-wiring.json" with {type:"json"};
test("CLI owner mounts point to the canonical physical sources and registered packages",()=>{
 const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli"),facade=readFileSync(resolve(base,"🧭️repo-cli/🦀️.rs"),"utf8"),manifest=resolve(base,"📦️packages/🦀️rust/Cargo.toml"),toml=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any,db=new Database(":memory:");
 try{for(const row of rows){const module=new RegExp('#\\[path = "([^\"]+)"\\]\\s*mod '+row.name+';','u').exec(facade),linked=toml.dependencies[row.package??""];const actual=module?"module":linked?"crate":"missing",oracle=db.query("select case when ?1=1 then 'module' when ?2=1 then 'crate' else 'missing' end as kind").get(module?1:0,linked?1:0) as {kind:string};expect(actual,row.name).toBe(row.kind);expect(oracle.kind).toBe(row.kind);if(module)expect(existsSync(resolve(base,"🧭️repo-cli",module[1]!))).toBe(true);if(linked){const target=resolve(dirname(manifest),linked.path,"Cargo.toml"),body=Bun.TOML.parse(readFileSync(target,"utf8")) as any;expect(body.package.name).toBe(row.package);}}}finally{db.close();}
});
