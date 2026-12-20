import {expect,test} from "bun:test";
import {createReleaseCompilerProgressV1} from "../🟦️.ts";
import schema from "../🧬️schema/release-progress.json" with {type:"json"};

test("rapid new artifacts are counted without flooding progress",()=>{
 let time=0;
 const sink=createReleaseCompilerProgressV1("diagnostics",()=>time)!;
 const artifact={reason:"compiler-artifact",fresh:false,filenames:["/owned/a.rlib"]};
 expect(sink.observe(artifact)?.resource).toBe(schema.definitions.Protocol.const.prefix+"1");
 for(let i=0;i<200;i++)expect(sink.observe(artifact)).toBeUndefined();
 time=schema.definitions.Protocol.const.intervalMilliseconds;
 expect(sink.observe(artifact)?.resource).toBe(schema.definitions.Protocol.const.prefix+"202");
 expect(sink.finish()).toBeUndefined();
 expect(sink.finish()).toBeUndefined();
 expect(sink.observe(artifact)).toBeUndefined();
});

test("completion publishes a pending count once and machine output is untouched",()=>{
 expect(createReleaseCompilerProgressV1(undefined)).toBeUndefined();
 expect(createReleaseCompilerProgressV1("compiler-records")).toBeUndefined();
 let time=0;
 const sink=createReleaseCompilerProgressV1("diagnostics",()=>time)!;
 const artifact={reason:"compiler-artifact",fresh:false,filenames:["/owned/a.rlib"]};
 expect(sink.observe(artifact)?.resource).toBe(schema.definitions.Protocol.const.prefix+"1");
 time=10;
 expect(sink.observe(artifact)).toBeUndefined();
 expect(sink.finish()?.resource).toBe(schema.definitions.Protocol.const.prefix+"2");
 expect(sink.finish()).toBeUndefined();
});
