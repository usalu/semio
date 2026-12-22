import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {reconcile} from "./reconcile-natural-publication-locks.ts";

test("edge insertion matches actual Cargo and refuses ambiguous ownership",async()=>{
 const before=await Bun.file("/Users/ueli/.l/3f08/c/e3406eae94c3/Cargo.lock").text(),after=await Bun.file("Cargo.lock").text();
 const stanza=(s:string)=>s.split("[[package]]").find(x=>x.includes('name = "semio-plugin-instance-natural-publication"'))!;
 expect(stanza(reconcile(before))).toBe(stanza(after));expect(reconcile(after)).toBe(after);
 expect(()=>reconcile(before.replace('name = "semio-plugin-document-media"','name = "other-document-media"'))).toThrow();
 expect(()=>reconcile(before+'\n[[package]]\nname = "semio-plugin-document-media"\nversion = "0.1.0"\n')).toThrow();
 const db=new Database(":memory:");try{const old=JSON.stringify((Bun.TOML.parse(before) as any).package.find((x:any)=>x.name==="semio-plugin-instance-natural-publication").dependencies),next=JSON.stringify((Bun.TOML.parse(reconcile(before)) as any).package.find((x:any)=>x.name==="semio-plugin-instance-natural-publication").dependencies);expect(db.query("select value from json_each(?1) except select value from json_each(?2)").all(next,old)).toEqual([{value:"semio-plugin-document-media"}]);}finally{db.close();}
});
