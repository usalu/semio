import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./task-queued-cancel.schema.json";
import fixture from "./task-queued-cancel.fixture.json";
test("exact owner transition contract agrees with SQLite",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true); const db=new Database(":memory:");
 for(const row of fixture){const result=db.query("select (?1 != \"queued\" or not ?2) as dispatch, (?1 = \"independent\" or not ?2) as survives").get(row.state,Number(row.cancel)) as {dispatch:number,survives:number}; expect(Boolean(result.dispatch)).toBe(row.dispatch); expect(Boolean(result.survives)).toBe(row.survives)} db.close();
});
test("detached native reproducer parses and live owner exposes the gap",async()=>{
 const p="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🦀️.rs"; const s=readFileSync(p,"utf8"); const start=s.indexOf("impl Drop for RequestFuture"); const end=s.indexOf("#[cfg(test)]",start); const drop=s.slice(start,end); expect(drop).toContain("take(self.id)"); expect(drop).not.toContain("outbound");
 const native=readFileSync(new URL("./task-queued-cancel-regression.rs",import.meta.url),"utf8"); const Parser=(await import("web-tree-sitter")).default; await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,""))); const tree=parser.parse(native); expect(tree.rootNode.hasError()).toBe(false); tree.delete(); parser.delete();
});
