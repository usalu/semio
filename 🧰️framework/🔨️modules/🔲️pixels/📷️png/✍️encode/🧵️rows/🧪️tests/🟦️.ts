/** 🧵️ sharp reads the streaming encoder's files back to the fixture pixels; run the Rust test with PNG_ROWS_ORACLE_OUTPUT first. */
import {expect,test} from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";

const directory=process.env.PNG_ROWS_ORACLE_OUTPUT;
function pixels(row:{width:number,height:number,noise?:boolean}) {
  let state=1;
  return Buffer.from(Array.from({length:row.width*row.height*4},(_,i)=>{
    if(!row.noise)return(i*fixture.multiplier+Math.floor(i/fixture.divisor))%256;
    state^=state<<13;state^=state>>>17;state^=state<<5;return state&255;
  }));
}

test("the fixture cases cover an odd size and several bands",()=>{
  expect(fixture.cases.some(row=>row.width%2===1&&row.height%2===1)).toBe(true);
  expect(fixture.cases.some(row=>row.height>row.bandRows)).toBe(true);
});
test.skipIf(!directory)("sharp decodes every streamed file to the source pixels",async()=>{
  for(const row of fixture.cases){
    const {data,info}=await sharp(`${directory}/${row.name}.png`).raw().toBuffer({resolveWithObject:true});
    expect([info.width,info.height,info.channels]).toEqual([row.width,row.height,4]);
    expect(data.equals(pixels(row))).toBe(true);
  }
});
