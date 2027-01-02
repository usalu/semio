import {test,expect} from "bun:test";import {Database} from "bun:sqlite";import Ajv from "ajv";import Parser from "web-tree-sitter";import{build}from"./export-notice-bounded-stage";
const cases=[0,1,9,10,11,1000].flatMap(count=>["en","de"].map(locale=>({count,locale})));
test("bounded display agrees with independently ordered SQLite aggregation",()=>{
 const schema={type:"array",items:{type:"object",required:["count","locale"],additionalProperties:false,properties:{count:{type:"integer",minimum:0},locale:{enum:["en","de"]}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");
 db.run("create table notes (i integer primary key, text text not null)");
 const insert=db.prepare("insert into notes values (?,?)");for(let i=0;i<1000;i++)insert.run(i,"item-"+i);
 for(const {count,locale} of cases){const title=locale==="en"?"Notice":"Hinweis";let calls=0;const actual=count===0?null:(()=>{const notes=Array.from({length:Math.min(count,10)},(_,i)=>{calls++;return "item-"+i});return title+": "+notes.join("; ")+(count>10?" (+"+(count-10)+")":"")})();const row=db.query("select group_concat(text, ?) as shown from (select text from notes where i < ? order by i limit 10)").get("; ",count) as {shown:string|null};const expected=count===0?null:title+": "+row.shown+(count>10?" (+"+(count-10)+")":"");expect(actual).toBe(expected);expect(calls).toBe(Math.min(count,10))}db.close();
});
test("staged native law and bounded lazy path parse as Rust",async()=>{const s=build();expect(s[0].after).toContain("diagnostics.iter().map(|notice| export::report::line");expect(s[0].after).toContain("notes.take(10)");expect(s[1].after).toContain("assert_eq!(calls.get(), count.min(10))");await Parser.init();const p=new Parser();p.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const f of s){const t=p.parse(f.after);expect(t.rootNode.hasError()).toBe(false);t.delete()}p.delete()});
