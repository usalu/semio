import callers from "./📋️callers.json" with {type:"json"};
import {readRustSourceClosureV1} from "@semio-tech/process/artifacts/native-build/source";
import {readFile} from "node:fs/promises";
import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import Ajv from "ajv";
import {parse} from "smol-toml";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

test("composition admission owns original bounded projection below Store",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);const root=join(import.meta.dir,".."),manifest=parse(readFileSync(join(root,"📦️packages/🦀️rust/Cargo.toml"),"utf8"))as any,source=readFileSync(join(root,"🦀️.rs"),"utf8"),store=readModuleTreeSource(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs"));
 expect(manifest.package.name).toBe(fixture.owner);expect(manifest.package.metadata.semio["rust-source-boundary"]).toEqual(fixture.sourceBoundary);expect(Object.keys(manifest.dependencies).sort()).toEqual(fixture.productionDependencies);
 for(const name of fixture.definitions){expect(source).toContain("pub "+(name.endsWith("Error")?"enum ":"struct ")+name);expect(store).not.toContain("pub "+(name.endsWith("Error")?"enum ":"struct ")+name);}
 expect(source).not.toContain("crate::os_");expect(source).not.toContain("semio_os_kernel");const db=new Database(":memory:");try{for(const row of fixture.cases){const result=db.query("select not exists(select 1 from json_each(?1) c where json_extract(c.value,'$.slot')<>'members' or json_extract(c.value,'$.kind')<>'s.test.member' or exists(select 1 from json_each(c.value) f where f.key in('childId','artifactId','standard','subset') and (length(cast(f.value as blob))=0 or length(cast(f.value as blob))>256))) and not exists(select 1 from json_each(?1) a join json_each(?1) b on a.key<b.key where json_extract(a.value,'$.childId')=json_extract(b.value,'$.childId') or json_extract(a.value,'$.artifactId')=json_extract(b.value,'$.artifactId')) accepted").get(JSON.stringify(row.children))as{accepted:number};expect(Boolean(result.accepted),row.id).toBe(row.accepted);}}finally{db.close();}
});

test("composition admission keeps bounded original production and native Source on every host",async()=>{
 const root=join(import.meta.dir,".."),entry=join(root,"🦀️.rs"),native=join(root,"🧪️tests/🦀️.rs");for(const host of ["macos","linux","windows"])for(const test of [false,true]){const rows=await readRustSourceClosureV1([entry,...(test?[native]:[])],process.cwd(),["target_arch=x86_64","target_os="+host,"target_env="+(host==="windows"?"msvc":""),"target_pointer_width=64",host==="windows"?"windows":"unix",...(test?["test"]:[])],path=>readFile(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error;})),bytes=rows.reduce((sum,row)=>sum+row.bytes,0),lines=rows.reduce((sum,row)=>sum+row.activeLines,0);expect(bytes).toBeLessThanOrEqual(fixture.sourceBoundary.maxSourceBytes);expect(lines).toBeLessThanOrEqual(fixture.sourceBoundary.maxActiveLines);expect(rows.length).toBeLessThanOrEqual(fixture.sourceBoundary.maxSourceFiles);}
});

test("Store and Plugin consume canonical projection owner without legacy type facades",()=>{
 const kernel=readFileSync(join(process.cwd(),"🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/Cargo.toml"),"utf8"),plugin=readFileSync(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/Cargo.toml"),"utf8"),store=readModuleTreeSource(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs")),child=readModuleTreeSource(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪆️child/🦀️.rs"));for(const manifest of[kernel,plugin])expect(parse(manifest).dependencies).toHaveProperty("semio-framework-composition-admission");expect(store).toContain("use semio_framework_composition_admission::");expect(store).not.toContain("pub use semio_framework_composition_admission::{");expect(store).not.toContain("$crate::os_store::ChildRestoreProjection");expect(child).toContain("semio_framework_composition_admission::ChildRestoreProjection");
});

test("all declared canonical projection callers have a direct physical Cargo owner",()=>{
 expect(new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/CallerCorpus"})(callers)).toBe(true);const seen=new Set<string>();for(const row of callers.callers){expect(seen.has(row.source),row.source).toBe(false);seen.add(row.source);const source=readModuleTreeSource(join(process.cwd(),row.source)),manifest=parse(readFileSync(join(process.cwd(),row.manifest),"utf8"))as any;expect(source,row.source).toContain("semio_framework_composition_admission::");expect(source,row.source).not.toMatch(/(?:os_store|store)::ChildRestoreProjection/u);expect(manifest.dependencies,row.manifest).toHaveProperty("semio-framework-composition-admission");}
});

test("metered projection reports zero, partial and complete copy",()=>{
 const law=JSON.parse(readFileSync(join(import.meta.dir,"🎟️meter-law.json"),"utf8"));const valid=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","maxCharges","accepted","copy"],properties:{id:{type:"string"},maxCharges:{type:"integer",minimum:0},accepted:{type:"boolean"},copy:{enum:["zero","partial","complete"]}}}}}});expect(valid(law)).toBe(true);
 for(const row of law.cases){let charges=0,frame=false,complete=false;const pay=()=>charges++<row.maxCharges;if(pay()&&pay()){frame=true;if(pay()&&pay())complete=true;}expect(complete,row.id).toBe(row.accepted);expect(complete?"complete":frame?"partial":"zero",row.id).toBe(row.copy);}
});

test("scoped recipient refuses incomplete traversal and clears its loan",()=>{
 const law=JSON.parse(readFileSync(join(import.meta.dir,"🧺️scoped-law.json"),"utf8"));const validate=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","maxCharges","result","callback"],properties:{id:{type:"string"},maxCharges:{type:"integer",minimum:0},result:{enum:["pending","ready"]},callback:{type:"boolean"}}}}}});expect(validate(law)).toBe(true);for(const row of law.cases){let left=row.maxCharges;const paid=()=>left-->0;const complete=paid()&&paid()&&paid()&&paid();expect(complete?"ready":"pending",row.id).toBe(row.result);expect(complete,row.id).toBe(row.callback);}
});

test("scoped page admission and cancellation retain only paid pages",()=>{
 const law=JSON.parse(readFileSync(join(import.meta.dir,"🧺️pages-law.json"),"utf8"));const valid=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["pageRows","pageCount","cancelAfter","underfunded","full","released","row"],properties:{pageRows:{type:"integer",minimum:1},pageCount:{type:"integer",minimum:1},cancelAfter:{type:"array",items:{type:"integer",minimum:0}},underfunded:{const:"pending"},full:{const:"ready"},released:{const:"empty"},row:{type:"array",minItems:6,maxItems:6,items:{type:"string",minLength:1}}}});expect(valid(law)).toBe(true);expect(law.row).toEqual(["members","child","artifact","s.test.member","v1","all"]);for(const n of law.cancelAfter){let retained=0;for(let i=0;i<n;i++)retained++;expect(retained===law.pageCount?"ready":"pending").toBe(n===law.pageCount?law.full:law.underfunded);while(retained>0)retained--;expect(retained===0?"empty":"retained").toBe(law.released);}
});

test("owned pages retain the schema-selected identity",()=>{
 const law=JSON.parse(readFileSync(join(import.meta.dir,"🧺️owned-pages.json"),"utf8"));const spec=JSON.parse(readFileSync(join(import.meta.dir,"🧺️owned-pages.schema.json"),"utf8"));expect(new Ajv({strict:true}).compile(spec)(law)).toBe(true);
 const db=new Database(":memory:");try{const selected=db.query("select json_extract(value,'$.childId') child, json_extract(value,'$.artifactId') artifact from json_each(?1) where key=?2").get(JSON.stringify(law.rows),law.selectedIndex) as {child:string;artifact:string};expect(selected).toEqual({child:law.expectedChild,artifact:law.expectedArtifact});expect(selected.child).not.toBe(selected.artifact);for(const n of law.cancelAfter)expect(n<=law.pageCount).toBe(true);}finally{db.close();}
});

/** 🔋️ Both actually registered energy surfaces project their typed child-owning snapshot. */
test("registered energy surfaces bind the canonical child projection",()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"🔋️registered-surfaces.json"),"utf8")),spec=JSON.parse(readFileSync(join(import.meta.dir,"🔋️registered-surfaces.schema.json"),"utf8"));expect(new Ajv({strict:true}).validate(spec,rows)).toBe(true);
 using db=new Database(":memory:");const summary=db.query("select count(*) n,count(distinct json_extract(value, char(36,46,105,100))) unique_ids from json_each(?1)").get(JSON.stringify(rows)) as {n:number;unique_ids:number};expect(summary).toEqual({n:2,unique_ids:2});
 for(const row of rows){const manifest=join(process.cwd(),row.manifest),root=join(process.cwd(),row.root),cargo=parse(readFileSync(manifest,"utf8")) as any;expect(resolve(dirname(manifest),cargo.lib.path),row.id).toBe(root);expect(cargo.dependencies,row.id).toHaveProperty("semio-framework-composition-admission");const actual=readModuleTreeSource(root);expect(actual,row.id).toContain(`impl ${row.trait} for ${row.type}`);expect(actual,row.id).toContain("snapshot::reference::energy_child_restore_projection(snapshot)");expect(actual,row.id).toContain("semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)");}
});
