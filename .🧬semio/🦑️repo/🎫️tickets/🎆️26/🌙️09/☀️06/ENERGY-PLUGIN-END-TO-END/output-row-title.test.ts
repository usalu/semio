import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";import f from "./output-row-title.fixture.json";import schema from "./output-row-title.schema.json";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
test("row title uses existing bilingual schema choices",async()=>{
 expect(new Ajv().validate(schema,f)).toBe(true);
 const meta=await Bun.file(base+"🧬️schema/🧬️mutations/🔋️model/📊️add-output-variable/🧬️schema/🔣️.json").json();
 const db=new Database(":memory:");
 for(const c of f.cases){expect(meta.properties.reportingFrequency["x-semio-ui"].options[c.id]).toEqual({en:c.en,de:c.de});
  for(const locale of ["en","de"] as const){const row=db.query("select ?1 || ' · ' || ?2 || ' · ' || ?3 as title").get(f.name,f.key,c[locale]) as any;expect(row.title).toBe([f.name,f.key,c[locale]].join(" · "));}}
 db.close();
});
test("catalogue derives cadence label from the existing input choices",async()=>{
 const source=await Bun.file(base+"✏️editor/🕹️interaction/🗂️catalogue/🦀️.rs").text();
 expect(source).toContain('leaf.input("reportingFrequency")');
 expect(source).toContain('value_of(row, "reporting_frequency")');
 expect(source).toContain('format!("{name} · {} · {cadence}"');
});

test("catalogue and native law parse",async()=>{const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const p of [base+"✏️editor/🕹️interaction/🗂️catalogue/🦀️.rs",base+"✏️editor/🕹️interaction/🗂️catalogue/🧪️tests/🔬️unit/🦀️.rs"]){const tree=parser.parse(await Bun.file(p).text());expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();});

test("output registration diagnostics describe the exact identity", async () => {
 for (const mutation of ["📊️add-output-variable", "📉️remove-output-variable"]) {
  const operation = (await Bun.file(base+"🧬️schema/🧬️mutations/🔋️model/"+mutation+"/🧬️schema/🔣️.json").json())["x-semio-energy-operation"];
  expect(operation.identity).toEqual(["name", "key", "reporting_frequency"]);
  expect(operation.diagnostics.duplicate.message).toBe("The output variable is already registered for this key and reporting frequency.");
 }
});
