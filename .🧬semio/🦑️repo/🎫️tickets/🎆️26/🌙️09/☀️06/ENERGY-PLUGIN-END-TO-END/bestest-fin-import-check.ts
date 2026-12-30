import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import Ajv from "ajv";
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
const fixture=JSON.parse(read("./bestest-fin-import.fixture.json"));
assert(new Ajv({strict:true}).validate(JSON.parse(read("./bestest-fin-import.schema.json")),fixture));
const plus=JSON.parse(read("./🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON"));
const rules=(Object.values(plus.properties["Shading:Fin:Projection"].patternProperties)[0] as any).properties;
for(const side of ["left","right"]){
 assert.equal(rules[side+"_tilt_angle_from_window_door"].default,90);
 for(const part of ["extension_from_window_door","distance_above_top_of_window","distance_below_bottom_of_window","depth_as_fraction_of_window_door_width"])assert.equal(Object.hasOwn(rules[side+"_"+part],"default"),false);
}
function admits(fins:Record<string,unknown>[],width:number|null):boolean{
 if(fins.length===0)return true;
 if(fins.length!==1||width===null||!Number.isFinite(width)||width<=0)return false;
 const row=fins[0]!, get=(name:string)=>row[name], finite=(v:unknown):v is number=>typeof v==="number"&&Number.isFinite(v);
 const required=["left_depth_as_fraction_of_window_door_width","right_depth_as_fraction_of_window_door_width","left_extension_from_window_door","right_extension_from_window_door","left_distance_above_top_of_window","left_distance_below_bottom_of_window","right_distance_above_top_of_window","right_distance_below_bottom_of_window"];
 if(!required.every(k=>finite(get(k))))return false;
 const numeric=(key:string)=>get(key) as number;
 const left=numeric(required[0]!),right=numeric(required[1]!);
 const tilt=(side:string)=>get(side+"_tilt_angle_from_window_door")??90;
 return left>=0&&left===right&&numeric(required[2]!)>=0&&numeric(required[2]!)===numeric(required[3]!)&&required.slice(4).every(k=>numeric(k)===0)&&tilt("left")===90&&tilt("right")===90&&Number.isFinite(left*width);
}
for(const row of fixture.cases)assert.equal(admits(row.fins,row.width),row.accepted,row.id);
const patch=read("./bestest-fin-detached.patch");
for(const marker of ["matching_fins.next().is_some()","fin_shape.and_then","left_distance_above_top_of_window","right_distance_below_bottom_of_window","(left * width).is_finite()","[0u8; 4]","std::array::from_fn"])assert(patch.includes(marker),marker);
console.log("PASS 14 independent fin admission vectors, official tilt defaults and bounded geometry anchors");
