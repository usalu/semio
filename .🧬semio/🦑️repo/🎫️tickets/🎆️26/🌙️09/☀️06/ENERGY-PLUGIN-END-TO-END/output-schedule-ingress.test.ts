import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🔬️unit/";const fixture=await Bun.file(base+"output-schedule.json").json();const schema=await Bun.file(base+"output-schedule.schema.json").json();
test("gate cases and positional IDF field have independent JSON/SQL agreement",()=>{
 expect(new Ajv({allowUnionTypes:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:");
 for(const c of fixture.cases){const value=JSON.stringify(c.fields);const sql=db.query("select case when json_type(?1,'$.schedule_name') is null or json_type(?1,'$.schedule_name')='null' or (json_type(?1,'$.schedule_name')='text' and trim(json_extract(?1,'$.schedule_name'))='') then 0 else 1 end as gated").get(value) as any;expect(Boolean(sql.gated)).toBe(c.notice);}
 expect(fixture.idf[1].text.split("Output:Variable,")[1].split(";")[0].split(",")[3]).toBe("Occupied");db.close();
});
test("owned decoder skips gates and audit delegates field",async()=>{
 const source=await Bun.file(base+"../../🦀️.rs").text(),audit=await Bun.file(base+"../../🔎️audit/🦀️.rs").text();
 expect(source).toContain("epjson.output.schedule-unsupported");
 expect(audit).toContain('"key_value", "variable_name", "reporting_frequency", "schedule_name"');
});

test("decoder, audit and native law parse",async()=>{const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const p of [base+"../../🦀️.rs",base+"../../🔎️audit/🦀️.rs",base+"🦀️.rs"]){const tree=parser.parse(await Bun.file(p).text());expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();});
