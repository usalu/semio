import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./scoped.schema.json";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {selectedCargoSyncManifestV1} from "../🟦️.ts";
import fixture from "./scoped.json";

test("scoped cargo owner is exact and already locked",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 const base=mkdtempSync(join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/cargo-owner-"));
 try {
  for(const name of ["alpha","beta"]){mkdirSync(join(base,name));writeFileSync(join(base,name,"Cargo.toml"),"[workspace]\n");writeFileSync(join(base,name,"Cargo.lock"),"version = 4\n");}
  using db=new Database(":memory:");const q=db.query("SELECT EXISTS(SELECT 1 FROM json_each(?1) WHERE value=?2) AS valid");
  for(const row of fixture.cases){const read=()=>selectedCargoSyncManifestV1(base,row.manifest,fixture.roster);expect(Boolean((q.get(JSON.stringify(fixture.roster),row.manifest) as {valid:number}).valid),row.manifest).toBe(row.valid);if(row.valid)expect(read()).toBe(row.manifest);else expect(read).toThrow();}
  rmSync(join(base,"alpha","Cargo.lock"));expect(()=>selectedCargoSyncManifestV1(base,"alpha/Cargo.toml",fixture.roster)).toThrow();
 } finally {rmSync(base,{recursive:true,force:true});}
});
