import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import rows from "./🔣️runtime-groups.json" with {type:"json"};
import schema from "./🔣️runtime-groups.schema.json" with {type:"json"};

/** 🧩️ The live assembly delegates every declared app to its exact real owner, in descriptor order. */
test("stdio CAD runtime groups preserve registrations and owned construction",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 using db=new Database(":memory:");
 const counts=db.query(`select count(*) n,count(distinct json_extract(value, char(36,46,97,112,112,73,100))) ids,count(distinct json_extract(value, char(36,46,116,121,112,101))) types,sum(json_extract(value, char(36,46,114,111,108,101))=char(101,100,105,116,111,114)) editors from json_each(?1)`).get(JSON.stringify(rows));
 expect(counts).toEqual({n:20,ids:20,types:20,editors:10});
 const root=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),descriptor=JSON.parse(readFileSync(new URL("../🧩️component/🔣️.json",import.meta.url),"utf8"));
 const groups={editor:readFileSync(new URL("../🧩️apps/✏️editors/🦀️.rs",import.meta.url),"utf8"),viewer:readFileSync(new URL("../🧩️apps/👁️viewers/🦀️.rs",import.meta.url),"utf8")},registrations={editor:readFileSync(new URL("../🧩️apps/✏️editors/🪪️registration/🦀️.rs",import.meta.url),"utf8"),viewer:readFileSync(new URL("../🧩️apps/👁️viewers/🪪️registration/🦀️.rs",import.meta.url),"utf8")};
 const authority=JSON.parse(readFileSync(new URL("../../../🧩️composition/🔣️.json",import.meta.url),"utf8")).owners.find((row:{id:string})=>row.id==="stdio-cad");expect(authority.appLibraries.map((row:{variants:string[]})=>row.variants.length)).toEqual([10,10]);
 expect(descriptor.manifest.apps.map((app:{id:string})=>app.id)).toEqual(rows.map(row=>row.appId));
 expect((root.match(/builder = builder\.registered::</gu)??[]).length).toBe(20);
 expect(root).not.toMatch(/builder = builder\.(?:editor|viewer)::</u);
 expect((registrations.editor.match(/impl semio_plugin::plugin_app_close_prelude::AppCreate for /gu)??[]).length).toBe(10);
 expect((registrations.viewer.match(/impl semio_plugin::plugin_app_close_prelude::AppCreate for /gu)??[]).length).toBe(10);
 let prior=-1;
 for(const row of rows){
  const crate=row.role==="editor"?"semio_hub_stdio_cad_editors_registration":"semio_hub_stdio_cad_viewers_registration",group=groups[row.role],registrationSource=registrations[row.role],variant=row.marker.replace(/Create$/u, ""),name=variant.replace(/([a-z0-9])([A-Z])/gu,"$1_$2").toLowerCase();
  const call=`builder = builder.registered::<${crate}::${row.marker}>(${crate}::${name}_registration());`,at=root.indexOf(call);expect(at,row.appId).toBeGreaterThan(prior);prior=at;
  expect(group,row.appId).toContain(`VcsArtifactApp<${row.role==="editor"?"EditorApp":"ViewerApp"}<${row.type}>>`);
  const declaration=registrationSource.indexOf(`pub fn ${name}_registration()`),creation=registrationSource.indexOf(`impl semio_plugin::plugin_app_close_prelude::AppCreate for ${row.marker} {`);
  expect(declaration,row.appId).toBeGreaterThanOrEqual(0);expect(creation,row.appId).toBeGreaterThan(declaration);
  const registration=registrationSource.slice(declaration,registrationSource.indexOf("\n}",declaration)),instance=registrationSource.slice(creation,registrationSource.indexOf("\n}",creation));
  expect(registration,row.appId).toContain(`${row.role}_registration::<${row.type}>(${row.factory}())`);
  expect(instance,row.appId).toContain(`${row.role}_instance::<${row.type}, Self::App>`);
 }
});

import * as toml from "@iarna/toml";
import {join,resolve} from "node:path";
test("CAD generated package manifests match the declared workspace and lock edges",()=>{
 const hub=resolve(import.meta.dir,"../../../../.."),workspace=readFileSync(join(hub,"Cargo.toml"),"utf8"),lockText=readFileSync(join(hub,"Cargo.lock"),"utf8"),lock=Bun.TOML.parse(lockText) as {package:{name:string;dependencies?:string[]}[]};
 expect(toml.parse(lockText)).toEqual(lock);const members=(Bun.TOML.parse(workspace) as {workspace:{members:string[]}}).workspace.members,paths=["📦️packages/🦀️rust/Cargo.toml",... ["✏️editors","👁️viewers"].flatMap(role=>[`🧩️apps/${role}/📦️packages/🦀️rust/Cargo.toml`,`🧩️apps/${role}/🪪️registration/📦️packages/🦀️rust/Cargo.toml`])];
 for(const path of paths){const file=resolve(import.meta.dir,"..",path),text=readFileSync(file,"utf8"),manifest=Bun.TOML.parse(text) as {package:{name:string;workspace:string};dependencies:Record<string,unknown>;"dev-dependencies"?:Record<string,unknown>};expect(toml.parse(text)).toEqual(manifest);expect(resolve(file,"..",manifest.package.workspace)).toBe(hub);const entry=lock.package.find(row=>row.name===manifest.package.name);expect(entry).toBeDefined();expect([...(entry!.dependencies??[])].sort()).toEqual([...Object.keys(manifest.dependencies),...Object.keys(manifest["dev-dependencies"]??{})].sort());expect(file.length).toBeLessThanOrEqual(256);if(path.startsWith("🧩️apps/"))expect(members.some(member=>resolve(hub,member,"Cargo.toml")===file)).toBe(true);}
});
