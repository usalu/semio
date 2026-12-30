import { strict as assert } from "node:assert";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { cargoWorkspaceForManifest, cargoWorkspaceMembers, cargoMembershipFindingsV1, publishSelectedCargoWorkspaceMembershipV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
const base=mkdtempSync(join(import.meta.dir,"🗑️generated/standalone-"));
try {
 for(const [name,workspace,expected] of [["implicit","[workspace]\n",["root"]],["explicit","[workspace]\nmembers=[\".\"]\n",["root"]],["mixed","[workspace]\nmembers=[\"child\"]\n",["root","child"]]] as const){
  const root=join(base,name);mkdirSync(join(root,"child"),{recursive:true});
  writeFileSync(join(root,"Cargo.toml"),`${workspace}[package]\nname=\"root\"\nversion=\"0.1.0\"\n`);
  writeFileSync(join(root,"child/Cargo.toml"),"[package]\nname=\"child\"\nversion=\"0.1.0\"\n");
  const owner=cargoWorkspaceForManifest(root,"Cargo.toml");
  const rows=cargoWorkspaceMembers(root,owner).map(x=>x.name).sort();
  if(name==="implicit"){assert.equal(publishSelectedCargoWorkspaceMembershipV1(root,owner,"check",[owner]),false);assert.deepEqual(cargoMembershipFindingsV1(root,[owner],owner),[]);}
  const db=new Database(":memory:");db.run("create table actual(name text)");for(const value of rows)db.run("insert into actual values (?)",[value]);
  assert.deepEqual(db.query("select name from actual order by name").all().map((x:any)=>x.name),[...expected].sort());db.close();
 }
 console.log("standalone root membership: three vectors passed");
} finally {rmSync(base,{recursive:true,force:true});}
