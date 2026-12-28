/** ⏬️ On-demand fonts: declaration true to the file, states and notices as the shared cases say. */
import {expect,test} from "bun:test";
import opentype from "opentype.js";
import law from "./🧫️fixtures/🔣️.json";
import {neededOnDemandFonts,onDemandCovers,OnDemandFonts,ON_DEMAND_FONTS} from "../🟦️.ts";
import {ByteTreeJob} from "../../../../../../📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";

const root=new URL("../../../../../../../../",import.meta.url);

test("the declaration states the file as it is and as an independent parser reads it",async()=>{
  for(const font of ON_DEMAND_FONTS){
    const bytes=new Uint8Array(await Bun.file(new URL(encodeURI(font.file),root)).arrayBuffer()),parsed=opentype.parse(bytes.buffer);
    const tree=new ByteTreeJob(bytes.length);
    for(let at=0,length=tree.nextLength;length!==undefined;at+=length,length=tree.nextLength)tree.push(bytes.subarray(at,at+length));
    expect(tree.finish().reference).toEqual({root:font.root,byteSize:font.byteSize});
    const mapped=Object.keys(parsed.tables.cmap.glyphIndexMap).map(Number).filter(scalar=>parsed.tables.cmap.glyphIndexMap[scalar]!==0);
    expect(mapped.every(scalar=>onDemandCovers(font,scalar))).toBe(true);
    expect(font.coverage.reduce((sum,[first,last])=>sum+last!-first!+1,0)).toBe(mapped.length);
  }
},120000);

test("need, states, export waiting and notices follow the shared cases",()=>{
  for(const row of law.needed)expect(neededOnDemandFonts(row.missing).map(font=>font.family)).toEqual(row.families);
  for(const run of law.runs){
    const fonts=new OnDemandFonts(),family=ON_DEMAND_FONTS[0]!.family;
    for(const step of run.steps as {do:string;fetch?:number;size?:number;root?:string;state:string;waits:boolean;notice:string|null}[]){
      if(step.do==="want")expect(fonts.want(run.missing).length,run.name).toBe(step.fetch!);
      else if(step.do==="arrived")fonts.arrived(family,step.size!,step.root!);
      else if(step.do==="unreachable")fonts.unreachable(family);
      else fonts.retry();
      expect([fonts.state(family),fonts.exportWaits(run.missing),fonts.notices(run.missing)[0]?.key??null],run.name).toEqual([step.state,step.waits,step.notice]);
    }
  }
});
