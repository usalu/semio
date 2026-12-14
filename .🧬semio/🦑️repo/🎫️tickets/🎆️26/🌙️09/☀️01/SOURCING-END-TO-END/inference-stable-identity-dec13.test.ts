import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import cases from "./inference-stable-identity-dec13.json" with {type:"json"};
test("inference uses the authored executable id with separate registry scope",()=>{
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🦀️.rs","utf8");
 const identity=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪪️identity/🦀️.rs","utf8");
 const gltf=readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs","utf8");
 expect(source).toContain("ArtifactExecutableIdentity::named(self.metadata.inference_schema)");
 expect(source).toContain("self.metadata==other.metadata");
 expect(source).not.toContain("from_function_pointer");
 expect(identity).toContain("pub const fn named(id: &str)");
 expect(gltf).toContain("identity: service.metadata().inference_schema.to_owned()");
 const db=new Database(":memory:");try{for(const row of cases){const result=db.query("select ?1 = ?2 as same").get(row.left,row.right) as {same:number};expect(Boolean(result.same),row.name).toBe(row.equal);}}finally{db.close();}
});
