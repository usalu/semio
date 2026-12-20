/** 🗃️ Contract: the quarantine location of every vector equals the fixture and an independent Python model (`hashlib`), never exceeds the path budget however deep the source is, and the folder name keeps the 13-digit millisecond that ages it.
 * @see ../🟦️.ts @see ../🐍️.py @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {LOST_LAYOUT_POLICY_V1,lostCopyV1,lostEventPathV1,lostLocationV1} from "../🟦️.ts";

const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const python=process.env.SEMIO_PYTHON??"python3";

test("every vector validates, equals the fixture and the independent Python model, and stays within the path budget",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Location"});
 const run=spawnSync(python,["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("./🧫️fixtures/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as typeof vectors;
 expect(model).toEqual(vectors);
 for(const row of vectors){
  expect(validate(row),JSON.stringify(validate.errors)).toBe(true);
  const got=lostLocationV1(row.hlc,row.path);
  expect(got.folder).toBe(row.folder);
  expect(got.name).toBe(row.name);
  expect(got.relative).toBe(row.relative);
  expect(lostEventPathV1(row.hlc,row.path)).toBe(row.relative.replace(/^\.cache\/f\//u,""));
  expect(row.relative.length).toBeLessThanOrEqual(schema.definitions.Policy.const.directory.length+2+13+1+schema.definitions.Policy.const.digestCharacters+schema.definitions.Policy.const.maximumNameCharacters*4);
 }
});

test("the copy path joins the root, the folder and the name, and two paths of one hlc never share a folder",()=>{
 const a=lostCopyV1("/r/lost","1796961849176-000198-g1-server","x/a.ts"),b=lostCopyV1("/r/lost","1796961849176-000198-g1-server","y/a.ts");
 expect(a).not.toBe(b);
 expect(a.startsWith("/r/lost/1796961849176-")).toBe(true);
 expect(a.endsWith("/a.ts")).toBe(true);
});

test("the policy bound into the code equals the schema, so the module never reads the schema while it loads",()=>{
 expect<unknown>(LOST_LAYOUT_POLICY_V1).toEqual(schema.definitions.Policy.const);
});
