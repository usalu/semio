/** 🧪 Verifies that mapped products share one larger native ownership pass. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-distinct-solid-cases.json";
import {makeLargerSolidSourceFixture} from "./ifc-larger-solid-source-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const from=(name:string)=>import(pathToFileURL(resolve(geometry,name)).href);
const {addProvedAdvancedSolids}=await from("certified-placed-preview.ts");
const {parseIfc4x3Step}=await from("../step.ts");
const {extractIfc4x3Triangles}=await from("../geometry.ts");

test("two placed products reuse a single source ownership index",async()=>{
 const source=await makeLargerSolidSourceFixture(),snapshot=await parseIfc4x3Step(source);
 const progress:string[]=[];
 const control={signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
  if(value.completed===0&&["cap-direct-owners","cap-mapping-owners","certified-body-owners"].includes(value.phase))progress.push(value.phase);
 }};
 const actual=await addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),control,{read:async()=>source});
 expect(actual.artifact?.map((row:{productId:bigint})=>Number(row.productId))).toEqual(vectors.owners);
 expect(actual.artifact?.map((row:{entityId:bigint})=>Number(row.entityId))).toEqual(vectors.items);
 expect(progress).toEqual(["certified-body-owners"]);
},10000);
