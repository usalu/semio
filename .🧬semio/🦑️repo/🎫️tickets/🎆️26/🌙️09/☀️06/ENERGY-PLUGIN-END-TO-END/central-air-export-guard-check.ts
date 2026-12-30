import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/";
const bridge=readFileSync(root+"🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🌉️bridge/🦀️.rs","utf8");
const tests=readFileSync(root+"🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🔬️unit/🦀️.rs","utf8");
const idf=readFileSync(root+"⚡️idf/🦀️.rs","utf8");
const rows=JSON.parse(readFileSync(root+"🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🔬️unit/central-air-refusal.json","utf8"));
const schema={type:"array",minItems:3,items:{type:"object",additionalProperties:false,required:["name","loop","design","refuse"],properties:{name:{type:"string"},loop:{type:"boolean"},design:{type:"boolean"},refuse:{type:"boolean"}}}};
assert.ok(new Ajv({strict:true}).validate(schema,rows));
const db=new Database(":memory:");for(const row of rows){const result=db.query("select (?1 or ?2) as refusal").get(row.loop,row.design) as {refusal:number};assert.equal(Boolean(result.refusal),row.refuse);}db.close();
const section=(name:string)=>bridge.split("pub fn "+name)[1]!.split("\n}\n")[0]!;
for(const name of ["serialize_noticed","epjson_from_model_json"]){const text=section(name);assert.ok(text.indexOf("require_central_air_supported(&model)")>=0);assert.ok(text.indexOf("require_central_air_supported(&model)")<text.indexOf("encode_model_with_diagnostics(&model)"));}
assert.ok(!section("epjson_diagnostics_json").includes("require_central_air_supported"));assert.ok(idf.includes("crate::epjson::serialize_noticed(snapshot)"));assert.ok(idf.includes("crate::epjson::epjson_from_model_json(model_json)"));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));for(const src of [bridge,tests,idf])assert.equal(parser.parse(src).rootNode.hasError(),false);
console.log("PASS: Ajv and SQLite fixture, strict public routes before encode, diagnostic projection, Rust syntax");
