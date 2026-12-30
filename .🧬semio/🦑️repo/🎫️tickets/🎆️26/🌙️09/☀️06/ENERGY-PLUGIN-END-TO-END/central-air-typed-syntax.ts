import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import Parser from "web-tree-sitter";
import Ajv from "ajv/dist/2020";
const base=import.meta.dir;
const schema=JSON.parse(readFileSync(base+"/central-air-admission.schema.json","utf8"));
const vectors=JSON.parse(readFileSync(base+"/central-air-admission-vectors.json","utf8"));
const validate=new Ajv({strict:false}).compile(schema);
assert.ok(validate(vectors.base));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const file of ["central-air-typed-admission.rs","central-air-typed-export-tests.rs","central-air-cav-contributor.rs"]){assert.equal(parser.parse(readFileSync(base+"/"+file,"utf8")).rootNode.hasError(),false,file);}
console.log("PASS: normalized candidate validated with Ajv; three detached Rust files parsed");
