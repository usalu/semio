import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
test("provider admission carries the entire staged closure and exact codec owners",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 for(const c of cases){expect(validate(c.input)).toBe(true);db.run("drop table if exists p");db.run("drop table if exists r");db.run("drop table if exists c");db.run("create table p (plugin text, package text, version text)");db.run("create table r (plugin text, package text, version text, kind text, schema text)");db.run("create table c (plugin text, package text, version text)");for(const p of c.input.closure)db.run("insert into c values (?,?,?)",[p.pluginId,p.packageId,p.version]);for(const p of c.input.packages)db.run("insert into p values (?,?,?)",[p.pluginId,p.packageId,p.version]);for(const r of c.input.requirements)db.run("insert into r values (?,?,?,?,?)",[r.package.pluginId,r.package.packageId,r.package.version,r.kind,r.schema]);const result=db.query("select (select count(*)=count(distinct plugin) from p) and (select count(*) from p)=(select count(*) from c) and not exists(select 1 from c where not exists(select 1 from p where p.plugin=c.plugin and p.package=c.package and p.version=c.version)) and not exists(select 1 from r where not exists(select 1 from p where p.plugin=r.plugin and p.package=r.package and p.version=r.version)) and not exists(select 1 from r group by plugin,package,version,kind,schema having count(*)>1) as ok").get() as {ok:number};expect(!!result.ok).toBe(c.accepted);}
 db.close();
 const port=read("../../🦀️.rs"),normal=read("../../../../🏗️loader/🦀️.rs"),mixed=read("../../../../🏗️loader/🧩️mixed-registration/🦀️.rs");
 expect(port.includes("pub struct NativeCodecProviderSelectionV1")).toBe(true);expect(port.includes("pub closure:")).toBe(true);
 for(const source of [normal,mixed]){expect(source.includes("validate_native_provider_selection_v1(&selection)")).toBe(true);expect(source.includes("providers.preflight_selection(&selection)")).toBe(true);expect(source.indexOf("providers.preflight_selection(&selection)")).toBeLessThan(source.indexOf("providers.preview("));}
 expect(normal.indexOf("providers.preflight_selection(&selection)")).toBeGreaterThan(normal.indexOf("staged.push("));
});
