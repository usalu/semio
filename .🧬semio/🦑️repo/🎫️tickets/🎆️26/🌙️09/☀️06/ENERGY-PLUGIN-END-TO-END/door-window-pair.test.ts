import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Box2,Vector2} from "three";
const data=await Bun.file(new URL("./door-window-pair.fixture.json",import.meta.url)).json();
const rectangle={type:"array",minItems:4,maxItems:4,items:{type:"number"}};
test("independent rectangles agree on separated, touching and overlapping pairs",()=>{
 const validate=new Ajv({strict:false}).compile({type:"object",required:["window","cases"],properties:{window:rectangle,cases:{type:"array",items:{type:"object",required:["door","allowed"],properties:{door:{anyOf:[rectangle,{type:"null"}]},allowed:{type:"boolean"}}}}}});
 expect(validate(data)).toBe(true);
 const box=(r:number[])=>new Box2(new Vector2(r[0],r[1]),new Vector2(r[2],r[3]));
 for(const row of data.cases)expect(row.door!==null&&!box(data.window).intersectsBox(box(row.door))).toBe(row.allowed);
});
