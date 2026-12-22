/** 🧪️ The neutral crop-to-selection row against Sharp's own bounding box, and the command schema that admits it. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "../../🖼️pixel-edit/🧪️tests/fixtures.json";
import schema from "../🧬️schema/🔣️.json";

const row=fixture.cases.find(row=>row.payload.operation==="cropToSelection")!;

test("the command schema admits crop to selection and refuses an unknown operation",()=>{
  const validate=new Ajv({strict:false}).compile(schema);
  expect(validate(row.payload)).toBe(true);
  expect(validate({...row.payload,operation:"trim"})).toBe(false);
});

test("the expected window is Sharp's bounding box of the covered selection pixels",async()=>{
  const coverage=Buffer.alloc(4*3);
  for(const span of row.selection!)coverage.fill(span.coverage,span.start,span.start+span.length);
  const {info}=await sharp(coverage,{raw:{width:4,height:3,channels:1}}).trim({background:{r:0,g:0,b:0},threshold:0,lineArt:true}).raw().toBuffer({resolveWithObject:true});
  expect({x:0-info.trimOffsetLeft!,y:0-info.trimOffsetTop!,width:info.width,height:info.height}).toEqual({x:row.expected.x!,y:row.expected.y!,width:row.expected.width!,height:row.expected.height!});
});
