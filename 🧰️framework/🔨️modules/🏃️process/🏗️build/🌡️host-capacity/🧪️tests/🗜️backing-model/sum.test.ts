import{expect,test}from"bun:test";
import Ajv from"ajv";
import schema from"./sum.schema.json";
import{spawnSync}from"node:child_process";
import{hostBackingPressureMegabytesV1}from"../../📏️decision/🟦️.ts";
import cases from"./sum.json";

test("backing is the compressed and swapped counters, including unavailable counters",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",'import json,sys; print(json.dumps([(x["compressed"] or 0)+(x["swap"] or 0) for x in json.loads(sys.argv[1])]))',JSON.stringify(cases)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.expected));
 for(const row of cases)expect(hostBackingPressureMegabytesV1({compressedMegabytes:row.compressed,swapUsedMegabytes:row.swap})).toBe(row.expected);
});
