import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createReleaseCompilerUnitProgressV1} from "../../🟦️.ts";
import {formatScriptProcessActivityV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import progress from "../../../../../🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json" with {type:"json"};

test("unit progress counts only outcomes observed from the current broker",()=>{
 let now=100;const sink=createReleaseCompilerUnitProgressV1("diagnostics",()=>now)!;
 expect(createReleaseCompilerUnitProgressV1("compiler-records",()=>now)).toBeUndefined();
 expect(createReleaseCompilerUnitProgressV1(undefined,()=>now)).toBeUndefined();
 expect(sink.observe([])).toBeUndefined();
 const outcomes=[{exit:0,cache:{key:"a",recorded:true}},{exit:0,cache:null},{exit:1,cache:null},{exit:0,cache:{key:"b",recorded:false}}];
 const first=sink.observe(outcomes.slice(0,1));expect(first?.resource).toBe("cargo:release-compile:units:1:0:0");
 now+=1;expect(sink.observe(outcomes.slice(0,3))).toBeUndefined();
 now+=progress.const.tooling.minimumPublicationMilliseconds;const middle=sink.observe(outcomes);
 const db=new Database(":memory:");try{
  const expected=db.query("select sum(json_type(value,'$.cache')='object' and json_extract(value,'$.exit')=0) restored,sum(json_type(value,'$.cache')<>'object' and json_extract(value,'$.exit')=0) compiled,sum(json_extract(value,'$.exit')<>0) failed from json_each(?)").get(JSON.stringify(outcomes)) as {restored:number;compiled:number;failed:number};
  expect(middle?.resource).toBe(`cargo:release-compile:units:${expected.restored}:${expected.compiled}:${expected.failed}`);
  const frame={command:"repo",owner:"fixture",stage:"running" as const,activity:middle!};
  expect(formatScriptProcessActivityV1(frame,{SEMIO_LANGUAGE:"en"})).toContain("2 restored, 1 compiled, 1 failed");
  expect(formatScriptProcessActivityV1(frame,{SEMIO_LANGUAGE:"de"})).toContain("2 wiederhergestellt, 1 kompiliert, 1 fehlgeschlagen");
 }finally{db.close();}
 expect(sink.observe(outcomes,true)).toBeUndefined();expect(sink.observe([...outcomes,{exit:0}])).toBeUndefined();
});
test("settlement reports only new actual outcomes despite cadence",()=>{
 let now=0;const sink=createReleaseCompilerUnitProgressV1("diagnostics",()=>now)!;
 expect(sink.observe([{exit:0}])?.resource).toBe("cargo:release-compile:units:0:1:0");
 now=1;expect(sink.observe([{exit:0},{exit:1}],true)?.resource).toBe("cargo:release-compile:units:0:1:1");
 expect(sink.observe([{exit:0},{exit:1}],true)).toBeUndefined();
});
