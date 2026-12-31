import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { parse } from "smol-toml";
import fixture from "./presence-owner.json";
import schema from "./presence-owner.schema.json";

test("the channel delegates presence custody to its declared independent owner",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const manifest=parse(readFileSync(new URL("../📦️packages/🦀️rust/Cargo.toml",import.meta.url),"utf8")) as any;
 const owner=parse(readFileSync(new URL("../👥️presence-roster/📦️packages/🦀️rust/Cargo.toml",import.meta.url),"utf8")) as any;
 const entry=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),source=readFileSync(new URL("../👥️presence-roster/🦀️.rs",import.meta.url),"utf8");
 expect(owner.package.name).toBe(fixture.package); expect(manifest.dependencies[fixture.package]).toBeDefined(); expect(entry).toContain("use semio_os_channel_presence as presence");
 const member="🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/👥️presence-roster/📦️packages/🦀️rust", framework=parse(readFileSync("🧰️framework/Cargo.toml","utf8")) as any,workspace=parse(readFileSync("Cargo.toml","utf8")) as any;
 expect(framework.workspace.exclude.filter((value:string)=>value===member)).toHaveLength(1);expect(workspace.workspace.members.filter((value:string)=>value===`🧰️framework/${member}`)).toHaveLength(1);
 const owners=JSON.parse(readFileSync("📋️build-owners.json","utf8"));expect(owners.owners.filter((row:any)=>row.name===fixture.package&&row.root===`🧰️framework/${member}`)).toHaveLength(1);
 for(const name of fixture.exports) expect(source).toContain(name);
 const db=new Database(":memory:");try{const law=db.query("select ?1 * ?2 as bytes").get(fixture.maximumItems,fixture.maximumEntryBytes) as {bytes:number};expect(law.bytes).toBe(262144);}finally{db.close();}
});


test("all selected workspace locks name only the existing exact dependencies",()=>{
 for(const path of ["Cargo.lock","✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock","✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock"]){
  const lock=parse(readFileSync(path,"utf8")) as any, channel=lock.package.find((row:any)=>row.name==="semio-os-channel"), owner=lock.package.find((row:any)=>row.name===fixture.package);
  expect(channel.dependencies).toContain(fixture.package); expect(owner.dependencies).toEqual(["semio-framework-replication-command-ingress","semio-framework-replication-error","semio-framework-value"]); expect(owner.version).toBe("0.1.0");
 }
});
