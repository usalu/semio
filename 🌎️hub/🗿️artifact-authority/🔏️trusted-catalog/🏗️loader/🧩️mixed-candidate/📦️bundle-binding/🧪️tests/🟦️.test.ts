import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import {readFileSync} from "node:fs";
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
test("mixed bundle physical identity is checked before use and at final reread",()=>{
 const native=read("../../🦀️.rs"),db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema);
 for(const line of read("./🔣️.txt").trim().split("\n")){const [name,expected,actual,accepted]=line.split("|");const a=expected==="~"?"":expected!,b=actual==="~"?"":actual!;expect(validate({name,expected:a,actual:b,accepted:accepted==="1"})).toBe(true);const oracle=Object.values(db.query("select length(?) > 0 and ? = ?").get(a,a,b)!)[0]===1;expect(oracle).toBe(accepted==="1");expect(a.length>0&&Buffer.from(a).equals(Buffer.from(b))).toBe(oracle);}
 db.close();
 expect(native).toContain("bundle_binding::matches(bundle_bytes, &root_bundle)");
 expect(native).toContain("root.read_regular(&self.bundle_path, self.bundle_length, context)");
 expect(native).toContain("sha256(&bundle, context).await? != self.bundle_sha256");
 expect(native.indexOf("bundle_binding::matches(bundle_bytes, &root_bundle)")).toBeLessThan(native.indexOf("serde_json::from_slice(bundle_bytes)"));
 expect(native).toContain("verify_length(self.bundle_length, bundle.len())");
});
