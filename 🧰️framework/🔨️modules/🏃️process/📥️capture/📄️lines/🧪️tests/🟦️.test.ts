import {expect, test} from "bun:test";
import {observeProcessLinesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

for(const row of fixture.cases){
 test(row.name, async()=>{
  const script="const [pieces,count]=JSON.parse(process.argv[1]);for(let i=0;i<pieces.length;i++){for(let j=0;j<(i===0?count:1);j++)process.stdout.write(Buffer.from(pieces[i],'hex'));}";
  const seen:string[]=[];
  const child=observeProcessLinesV1(process.execPath,["-e",script,JSON.stringify([row.hex,row.repeat??1])],undefined,line=>seen.push(line),undefined,{maximumLineBytes:row.size,maximumLines:row.count});
  if(row.refusal)await expect(child).rejects.toThrow();else expect(await child).toBe(0);
  expect(seen).toEqual(row.length===undefined?row.lines:["x".repeat(row.length)]);
 });
}
