import {test,expect} from "bun:test";
import {build} from "./natural-reference-ui-stage";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/";
test("original owner and cancellation policy agrees with SQLite and schema",()=>{
 const fixture=JSON.parse(readFileSync(base+"save-owner.fixture.json","utf8")),schema=JSON.parse(readFileSync(base+"save-owner.schema.json","utf8"));
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 for(const c of fixture.cases){const o=fixture.owner;const row=db.query("select ((?1=?2 and ?3=?4 and ?5=?6) or ?11) and ?1=?2 and ?7 is ?8 and ?9 is ?10 as current").get(o.plugin,c.plugin,o.app,c.app,o.instance,c.instance,o.package,c.package,o.component,c.component,Number(c.backgroundOriginal)) as {current:number};expect(Boolean(row.current)).toBe(c.current)}
 db.close();
});
test("staged reference, correlation, ordinary text, and original owner notice remain wired",async()=>{
 const staged=[...build()], source=staged.map(([,v])=>v.after).join("\n");
 for(const anchor of ["peer.request_typed(AppCommand::MediaOut", "one_save_reply(outcome.frames, sequence, super::super::wasm_program_exchange::app_frame_program_fault)", "reference_preserves_declared_fault_and_skips_cancelled_request", "correlated_save_preserves_the_natural_idf_fault", "energy.export.natural-idf-loss", "completion.owner_current && !completion.cancel_requested", "session.app.fault_notices", "error.text == \"timeTravel.frozen\""])expect(source).toContain(anchor);
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [path,file] of staged){const tree=parser.parse(file.after);expect({path,error:tree.rootNode.hasError()}).toEqual({path,error:false});tree.delete()}parser.delete();
});
