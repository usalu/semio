import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import fixture from "./typed-archive-ingress.json" with {type:"json"};

test("typed archive restore uses the ingress-owned public intent",()=>{
 const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
 const ingress=readFileSync(root+"📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs","utf8");
 const typed=readFileSync(root+"🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs","utf8");
 expect(ingress).toMatch(new RegExp(`pub use semio_plugin_document_media::\\{[^}]*\\b${fixture.type}\\b`));
 expect(typed).toContain(`${fixture.owner}::${fixture.type}::${fixture.variant}`);
});

test("archive ingress retains the exact intent across both admission paths",()=>{
 const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
 const source=readFileSync(root+"📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🦀️.rs","utf8");
 const begin=source.slice(source.indexOf("pub fn begin_document_archive_load("),source.indexOf("pub fn note_envelope_decode_refusal("));
 expect(begin.includes("intent: ArchiveLoadIntent")).toBe(true);
 expect(begin.includes("entry.intent == intent")).toBe(true);
 expect(begin.match(/active\.intent = intent/g)?.length).toBe(2);
 expect(begin.includes("intent != ArchiveLoadIntent::Restore||pages.is_some()")).toBe(true);
 expect(begin.includes("if intent == ArchiveLoadIntent::Merge")).toBe(true);
 expect(fixture.intents).toEqual([{name:"Restore",picker:true,paged:true},{name:"Merge",picker:false,paged:false},{name:"Copy",picker:false,paged:true}]);
});

test("application archive callers preserve restore and merge intent",()=>{
 const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
 const app=readFileSync(root+"🔌️plugin-app-impl/🦀️.rs","utf8");
 const callers=[...app.matchAll(/fn (begin_(?:command_)?document_archive_(?:load|merge))\([^\n]*?self\.members_ctx\(\)\.begin_document_archive_load\([^\n]*?,admission,([^,]+),cx\)/g)];
 expect(Object.fromEntries(callers.map(([,name,intent])=>[name,intent]))).toEqual(Object.fromEntries(Object.entries(fixture.callers).map(([name,intent])=>[name,`semio_plugin_document_media::ArchiveLoadIntent::${intent}`])));
});
