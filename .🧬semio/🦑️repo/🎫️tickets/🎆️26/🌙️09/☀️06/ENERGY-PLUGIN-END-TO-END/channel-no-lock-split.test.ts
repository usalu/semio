import {test,expect} from "bun:test";import {Database} from "bun:sqlite";import {readFileSync} from "node:fs";import {buildCombined} from "./channel-writer-test-owner-stage";
const b="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/";
test("no-lock split preserves records, laws, and bounded retirement",async()=>{
 const m=buildCombined(),get=(p:string)=>m.get(b+p)!,record=get("🪪️wire-entries/🦀️.rs").before!,at=record.indexOf("//#region 🔖️ChildPackEntry");
 expect(get("📦️archive/📂️wire-records/🦀️.rs").after).toContain(record.slice(at));
 const root=get("🦀️.rs").after;for(const name of ["ChildHeadPackEntry","ChildPackEntry","WindowConfigPackEntry"])expect(root).toContain(name);
 const scope=get("🎚️media-port-scope/🦀️.rs").before!,scopeTest=get("🧪️tests/🎚️media-port-scope/🦀️.rs").after;
 const oldScope=scope.slice(scope.indexOf("    #[test]"),scope.lastIndexOf("\n}")).replace("../🧪️tests/🧫️fixtures/🎚️media-port-scope/🔣️.json","../🧫️fixtures/🎚️media-port-scope/🔣️.json").trimEnd();
 expect(scopeTest.slice(scopeTest.indexOf("    #[test]")).trimEnd()).toBe(oldScope);
 expect(JSON.parse(readFileSync(b+"🧪️tests/🧫️fixtures/🎚️media-port-scope/🔣️.json","utf8")).cases.length).toBe(12);
 const writer=get("🗜️codec/🧩️wire-combinators-and-writers/🦀️.rs").before!,newWriter=get("🧪️tests/🎟️field-preflight/🦀️.rs").after;
 let oldWriter=writer.slice(writer.indexOf("    struct CountingSource"),writer.lastIndexOf("\n}"));
 oldWriter=oldWriter.replaceAll('include_str!("🧪️field-preflight.json")','include_str!("../../🗜️codec/🧩️wire-combinators-and-writers/🧪️field-preflight.json")').replace("writer.bytes, 0","writer.bytes_written(), 0").trimEnd();
 expect(newWriter.slice(newWriter.indexOf("    struct CountingSource")).trimEnd()).toBe(oldWriter);
 expect((newWriter.match(/#\[test\]/g)??[]).length).toBe(3);
 const db=new Database(":memory:");
 for(const row of [{present:0,n:0,budget:0,result:null},{present:1,n:0,budget:0,result:0},{present:1,n:5,budget:4,result:0},{present:1,n:5,budget:5,result:5}]){
  const actual=db.query("select case when ?1=0 then null when ?2>?3 then 0 else ?2 end as amount").get(row.present,row.n,row.budget) as {amount:number|null};expect(actual.amount).toBe(row.result);
 }
 db.close();
 const parserModule=(await import("web-tree-sitter")).default;await parserModule.init();const parser=new parserModule();parser.setLanguage(await parserModule.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const [p,f] of m)if(p.endsWith(".rs")){const errors=(source:string)=>{const tree=parser.parse(source),found:string[]=[];function visit(n:any){if(n.type==="ERROR"||n.isMissing())found.push(n.type+":"+n.text);for(const c of n.children)if(c.hasError()||c.type==="ERROR"||c.isMissing())visit(c)}visit(tree.rootNode);tree.delete();return found};expect(errors(f.after),p).toEqual(f.before===null?[]:errors(f.before))}parser.delete();
});
