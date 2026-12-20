import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createReleaseCompilerProgressV1,type CargoCompilerRecordOutputV1} from "../../🟦️.ts";
import {formatScriptProcessActivityV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const observations=`with recursive input as (
 select cast(key as integer) idx,json_extract(value,'$[0]') at,json_extract(value,'$[1]') record from json_each(?1)
), completed as (
 select row_number() over (order by idx) completed,at
 from input join json_each(?2) records on records.key=input.record
 where ?3='diagnostics' and json_extract(records.value,'$.reason')='compiler-artifact' and json_type(records.value,'$.fresh')='false'
 and json_array_length(records.value,'$.filenames')>0
), emitted(completed,at) as (
 select completed,at from completed where completed=1
 union all
 select c.completed,c.at from completed c join emitted e
 on c.completed=(select min(completed) from completed where completed>e.completed and at>=e.at+?4)
), final as (
 select completed,at from emitted
 union
 select completed,at from completed where ?5 and completed=(select max(completed) from completed)
)
select completed,at-?6 elapsed from final order by completed`;

for(const row of fixture.cases)test(row.name,()=>{
 const database=new Database(":memory:");
 try{
  const expected=database.query(observations).all(JSON.stringify(row.records),JSON.stringify(fixture.records),row.output,fixture.minimumPublicationMilliseconds,Number(row.success),row.start) as {completed:number;elapsed:number}[];
  expect(expected.map(({completed,elapsed})=>[completed,elapsed])).toEqual(row.expected);
  let now=row.start;
  const progress=createReleaseCompilerProgressV1(row.output as CargoCompilerRecordOutputV1,()=>now);
  const events=row.records.flatMap(([at,index])=>{
   now=at!;
   const event=progress?.observe(fixture.records[index!]);
   return event?[event]:[];
  });
  const final=row.success?progress?.finish():undefined;
  if(final)events.push(final);
  expect(events).toEqual(expected.map(({completed,elapsed})=>({resource:"cargo:release-compile:artifacts:"+completed,mode:"shared",elapsedMs:elapsed})));
  const sample=events.find(event=>event.resource.endsWith(":3"));
  if(sample){
   const frame={command:fixture.command,owner:"release-fixture",stage:"running" as const,activity:sample};
   expect(formatScriptProcessActivityV1(frame,{SEMIO_LANGUAGE:"en"})).toBe(fixture.render.en);
   expect(formatScriptProcessActivityV1(frame,{SEMIO_LANGUAGE:"de"})).toBe(fixture.render.de);
   expect(formatScriptProcessActivityV1(frame,{})).toBe(fixture.render.en+"\n"+fixture.render.de);
  }
 }finally{database.close();}
});
