import {test,expect} from "bun:test";
import sharp from "sharp";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {PreparedRasterSourceWork} from "../../🧵️mounted/🖼️asset/🟦️.ts";
import {RetainedWorkLedger} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";

test("same-id candidate pixels and cancellation follow the neutral raster fixture",async()=>{
 const stock={maximumItems:1_000_000,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<20,maximumReleaseBytes:1<<20,maximumDepth:128},turn=<T>(owner:{advance(items:number,ledger:RetainedWorkLedger):T})=>owner.advance(4096,new RetainedWorkLedger(stock));
 const asset=(pixels:number[])=>({id:fixture.id,image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(pixels)}}),original=asset(fixture.original),replacement=asset(fixture.replacement),db=new Database(":memory:");
 try{expect((db.query("select ?1 = ?2 and ?3 != ?4 ok").get(original.id,replacement.id,JSON.stringify(fixture.original),JSON.stringify(fixture.replacement)) as {ok:number}).ok).toBe(1);const job=new PreparedRasterSourceWork(original,8192,8192);while(!turn(job).done){}const done=job.intoRetirement(),value=done.output!;expect(value.asset).toBe(original);expect(value.asset).not.toBe(replacement);const uri=new TextDecoder().decode(value.uri.bytes),png=Buffer.from(uri.slice(uri.indexOf(",")+1),"base64");expect([[value.asset.id,uri]]).toEqual(fixture.rasterSources);expect(Array.from(await sharp(png).ensureAlpha().raw().toBuffer())).toEqual(fixture.original);while(!done.job.terminalIsEmpty())turn(done.job);while(!value.uri.terminalIsEmpty())turn(value.uri);
 for(const steps of fixture.cancelTurns){const job=new PreparedRasterSourceWork(original,8192,8192);for(let n=0;n<steps;n++)if(turn(job).done)break;job.cancel();const done=job.intoRetirement();expect(done.output).toBeNull();while(!done.job.terminalIsEmpty())turn(done.job);}
 }finally{db.close();}
});
