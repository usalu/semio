/** 🗂️ The font list, its search, stand-ins and the stepped intake follow the shared cases. */
import {expect,test} from "bun:test";
import law from "./🧫️fixtures/🔣️.json";
import {FontIntake,fontEntries,resolveTextFont,type CarriedFace} from "../🟦️.ts";
import {byteChunks} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";

const carried=law.carried as unknown as CarriedFace[],bundled=law.bundled as unknown as [string,string,boolean][];
const framework=new URL("../../../../../../../../../../../../../🧰️framework/",import.meta.url);

test("the font list and its search follow the shared cases",()=>{
  for(const row of law.lists)expect(fontEntries(bundled,carried,law.named,row.query).map(entry=>[entry.family,entry.missing,entry.weights,entry.italic])).toEqual(row.rows as never);
});
test("a missing font is named and nothing is replaced",()=>{
  for(const row of law.resolutions){
    const resolved=resolveTextFont(row.family===null?undefined:{family:row.family},row.weight,row.italic,"Anta",carried);
    expect(resolved.asset).toBe(row.asset);
    if(row.notice===null)expect(resolved.notice).toBeNull();else expect(resolved.notice!.en.includes("is missing")).toBe(row.notice==="missing");
  }
});
test("a font file enters chunk by chunk under one reference",async()=>{
  const bytes=new Uint8Array(await Bun.file(new URL(law.intake,framework)).arrayBuffer()),intake=new FontIntake(bytes,[],0),stored:number[]=[];
  for(let step=intake.step();step!==null;step=intake.step())stored.push(step.chunk.length);
  const{asset,root}=intake.finish();
  expect(stored.reduce((sum,length)=>sum+length,0)).toBe(bytes.length);
  expect(byteChunks({root:asset.root,byteSize:asset.byteSize},root).map(chunk=>chunk.bytes)).toEqual(stored);
  expect(asset.family).toBe("Libertinus Serif");
});
