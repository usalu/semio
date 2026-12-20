import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createReleaseCompilerUnitProgressV1,type CargoCompilerRecordOutputV1,type ReleaseCompilerUnitOutcomeV1} from "../🟦️.ts";
import progressSchema from "../../../../🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json" with {type:"json"};
import cases from "./release-units.json" with {type:"json"};

const policy=progressSchema.const.tooling;
const counts=`select count(*) filter(where json_extract(value,'$[0]')=0 and json_extract(value,'$[1]') is not null)||':'||
 count(*) filter(where json_extract(value,'$[0]')=0 and json_extract(value,'$[1]') is null)||':'||
 count(*) filter(where json_extract(value,'$[0]')<>0) text,count(*) total from json_each(?)`;

test.each(cases)("$name",row=>{
 using db=new Database(":memory:");
 let now=0,last=-Infinity,published=0,finished=false;
 const sink=createReleaseCompilerUnitProgressV1(row.output as CargoCompilerRecordOutputV1,()=>now),oracle:string[]=[],actual:string[]=[];
 for(const turn of row.turns){
  now=turn.at;
  const units=turn.units.map(([exit,cache])=>({exit,cache})) as unknown as ReleaseCompilerUnitOutcomeV1[];
  const event=sink?.observe(units,turn.settled);
  if(event)actual.push(event.resource);
  const seen=db.query(counts).get(JSON.stringify(turn.units)) as {text:string;total:number};
  if(row.output==="diagnostics"&&!finished&&seen.total>published&&(turn.settled||now-last>=policy.minimumPublicationMilliseconds)){oracle.push(seen.text);published=seen.total;last=now;}
  finished||=turn.settled;
 }
 expect(oracle).toEqual(row.expected);
 expect(actual).toEqual(row.expected.map(text=>policy.releaseUnits.resourcePrefix+text));
});
