import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./save-reply-correlation.schema.json";
import fixture from "./save-reply-correlation.fixture.json";
test("correlation precedence agrees with the independent SQLite law",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:");for(const row of fixture){const result=db.query("select case when ?1=0 then \"missing\" when ?1>1 then \"ambiguous\" when not ?2 then \"foreign\" else \"typed\" end result").get(row.replies,Number(row.matching)) as {result:string};expect(result.result).toBe(row.result)}db.close()});
test("the native seam retains caller-selected errors and parses",async()=>{const p="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📥️driver.rs",s=readFileSync(p,"utf8");expect(s).toContain("fn one_save_reply<E: From<&\x27static str>>");expect(s).toContain("fault: impl FnOnce(&[u8], &[u8]) -> E");expect(s).toContain("save_reply_preserves_typed_fault_and_rejects_foreign_or_multiple_replies");const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));const tree=parser.parse(s);expect(tree.rootNode.hasError()).toBe(false);tree.delete();parser.delete()});
