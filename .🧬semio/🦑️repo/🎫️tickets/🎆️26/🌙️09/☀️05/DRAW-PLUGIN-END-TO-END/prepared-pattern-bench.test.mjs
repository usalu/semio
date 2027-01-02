import {test} from "bun:test";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
const {PreparedFill,samplePattern}=await import(pathToFileURL(process.env.PATTERN_SOURCE).href);
const {Bank}=await import(pathToFileURL(process.env.PATTERN_BANK).href);
test("prepared pattern sampling benchmark",async()=>{
const fixture=JSON.parse(await readFile(process.env.PATTERN_FIXTURE,"utf8")),bank=new Bank(),paint=new PreparedFill(fixture.fill,fixture.tile);
for(let i=0;i<1000;i++)if(bank.turn(paint,work=>paint.advance(1,work),1).done)break;
const points=fixture.samples.map(row=>row.point),rounds=300000;
function time(fn){let sum=0;const start=performance.now();for(let i=0;i<rounds;i++){const value=fn(points[i%points.length]);sum+=value[0]+value[1]+value[2]+value[3];}return {ms:performance.now()-start,sum};}
try{for(let i=0;i<2;i++){time(p=>samplePattern(fixture.fill,fixture.tile,p));time(p=>paint.sample(p));}
 const raw=[],prepared=[];for(let i=0;i<5;i++){const a=i%2?time(p=>paint.sample(p)):time(p=>samplePattern(fixture.fill,fixture.tile,p)),b=i%2?time(p=>samplePattern(fixture.fill,fixture.tile,p)):time(p=>paint.sample(p));raw.push(i%2?b:a);prepared.push(i%2?a:b);}
 if(raw.some((v,i)=>v.sum!==prepared[i].sum))throw Error("sampling changed");const median=values=>values.map(v=>v.ms).sort((a,b)=>a-b)[2];console.log({rounds,rawMedianMs:median(raw),preparedMedianMs:median(prepared),checksum:raw[0].sum,raw:raw.map(x=>x.ms),prepared:prepared.map(x=>x.ms)});
}finally{bank.close(paint.intoRetirement());bank.conserved();}

});
