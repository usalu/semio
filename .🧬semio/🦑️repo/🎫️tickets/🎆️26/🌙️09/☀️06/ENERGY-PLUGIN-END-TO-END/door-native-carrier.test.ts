import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import Ajv from "ajv";
import {resolve} from "node:path";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {ShapeUtils, Vector2} from "three";
import law from "./door-native-carrier.fixture.json" with {type:"json"};
import schema from "./door-native-carrier.schema.json" with {type:"json"};
test("authored door has its own identity, references and exact ring",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 const source="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json";
 const model=JSON.parse(readFileSync(source,"utf8")),door=law.door,host=model.surfaces.find((s:any)=>s.id===door.surface_id);
 expect(host.name).toBe("East Wall");expect(model.constructions.some((c:any)=>c.id===door.construction_id)).toBe(true);
 expect(model.fenestrations.map((w:any)=>w.id)).toEqual(law.expectedWindows);expect(model.fenestrations.some((w:any)=>w.id===door.id||w.surface_id===door.surface_id)).toBe(false);
 expect(door.vertices_m.every(v=>v[0]===8&&v[1]>=0&&v[1]<=6&&v[2]>=0&&v[2]<=2.7)).toBe(true);
 const area=Math.abs(ShapeUtils.area(door.vertices_m.map(v=>new Vector2(v[1],v[2]))));expect(area).toBe(law.expectedDoorArea);expect(area).toBe(door.area_m2);
 const sql=new Database(":memory:"),row=sql.query("select json_extract(?1,'$.id') id, json_extract(?1,'$.surface_id') host, json_extract(?1,'$.construction_id') construction, json_array_length(json_extract(?1,'$.vertices_m')) corners").get(JSON.stringify(door)) as any;
 expect(row).toEqual({id:500,host:41,construction:30,corners:4});sql.close();
});

test("the exact staged model schema admits the authored door and rejects field loss",()=>{
 const root=process.cwd(),stage=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/door-native-carrier"),readLandPolicyV1());stage.verify();stage.verifyInputs(root);
 const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any",path=base+"/🧬️schema/📸️snapshot/⚡️model/🔣️.json";
 const bytes=stage.changeset.bytes.get(path);expect(bytes).toBeDefined();const document=JSON.parse(new TextDecoder().decode(bytes));
 const testPath=base+"/🚪️io/🧪️tests/🔬️round-trip/🦀️.rs",testBytes=stage.changeset.bytes.get(testPath);expect(testBytes).toBeDefined();expect(new TextDecoder().decode(testBytes)).toContain(JSON.stringify(law.door));
 const model=JSON.parse(readFileSync(base+"/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json","utf8"));model.doors=[law.door];
 const validate=new Ajv({strict:false}).compile(document);expect(validate(model)).toBe(true);
 const incomplete=structuredClone(model);delete incomplete.doors[0].construction_id;expect(validate(incomplete)).toBe(false);
});
