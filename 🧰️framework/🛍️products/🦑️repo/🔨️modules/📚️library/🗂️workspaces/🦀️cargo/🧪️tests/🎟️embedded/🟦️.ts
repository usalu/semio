import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {cargoWorkspaceForManifest,cargoWorkspaceMembers} from "../../🟦️.ts";

const manifest="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/Cargo.toml";
test("the embedded compiler scheduler has exact root workspace member authority",()=>{
 const root=process.cwd(),doc=Bun.TOML.parse(readFileSync(join(root,"Cargo.toml"),"utf8")) as any,db=new Database(":memory:");
 try{const row=db.query("SELECT EXISTS(SELECT 1 FROM json_each(?1) WHERE value=?2) AS member, EXISTS(SELECT 1 FROM json_each(?3) WHERE value=?4) AS manifest").get(JSON.stringify(doc.workspace.members),dirname(manifest),JSON.stringify(doc.workspace.metadata.semio.repository["member-manifests"]),manifest) as {member:number;manifest:number};expect(row).toEqual({member:1,manifest:1});const owner=cargoWorkspaceForManifest(root,manifest);expect(owner.manifest).toBe("Cargo.toml");const found=cargoWorkspaceMembers(root,owner,undefined,manifest);expect(found.map(x=>x.manifest)).toContain(manifest);}finally{db.close();}
});
