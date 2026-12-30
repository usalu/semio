import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import fixture from "./note-svg-owner-cases.json";
import schema from "./note-svg-owner-schema.json";
const base="✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/";
const entries={
 mutations:"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs",
 v1:"🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs", artifact:"🦀️.rs"
} as const;
test("WASIP2 SVG ownership and direct imports match the neutral contract",async()=>{
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const reader=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
 const cfg=['target_arch=wasm32','target_os=wasi','target_env=p2','target_family=wasm','target_pointer_width=32'];
 const db=new Database(":memory:");
 try{
  db.exec("create table sources(owner text, path text, bytes integer)");
  const insert=db.prepare("insert into sources values(?,?,?)");
  for(const [owner,entry] of Object.entries(entries)){
   const closure=await reader.readRustSourceClosureV1([base+entry],process.cwd(),cfg,async (p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}});
   for(const file of closure)insert.run(owner,file.path,file.bytes);
  }
  for(const row of fixture.owners){
   const actual=db.query("select count(*) n from sources where owner=? and substr(path,-length(?))=?").get(row.id,fixture.source,fixture.source) as {n:number};
   expect(actual.n).toBe(row.occurrences);
   const size=db.query("select sum(bytes) n from sources where owner=?").get(row.id) as {n:number};
   expect(size.n).toBeLessThanOrEqual(fixture.budget);
  }
  const manifest=Bun.TOML.parse(await Bun.file(base+"🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml").text()) as {dependencies:Record<string,unknown>};
  for(const name of fixture.dependencies)expect(manifest.dependencies[name],name).toBeDefined();
  const io=await Bun.file(base+"🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs").text();
  const hub=await Bun.file(base+"🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🦀️.rs").text();
  const root=await Bun.file(base+"🦀️.rs").text();
  expect(io).toContain("pub mod semio_hubs;");
  expect(hub).toContain("pub fn drawing_to_note(");
  expect(root).toContain("pub use semio_s_artifact_note_note_v1::standards::v1::subsets::any::io::import::deserializers::artifacts::svg;");
 }finally{db.close()}
});

test("document hub uses the direct snapshot owner and schema alias",async()=>{
 const manifestPath=base+"🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml";
 const manifest=Bun.TOML.parse(await Bun.file(manifestPath).text()) as {dependencies:Record<string,{path:string}>};
 const dependency=manifest.dependencies["semio-s-artifact-stdio-semio-document-snapshot"];
 expect(dependency).toBeDefined();
 const owner=Bun.TOML.parse(await Bun.file(resolve(manifestPath,"..",dependency!.path,"Cargo.toml")).text()) as {package:{name:string}};
 expect(owner.package.name).toBe("semio-s-artifact-stdio-semio-document-snapshot");
 const hub=await Bun.file(base+"🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🦀️.rs").text();
 expect(hub).toContain("use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::");
 expect(hub).not.toContain("use semio_s_artifact_stdio_semio_document::schema::snapshot::");
 const root=await Bun.file(base+"🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs").text();
 expect(root).toContain("extern crate semio_framework_schema as framework_schema;");
 expect(manifest.dependencies["semio-framework-schema"]).toBeDefined();
});
