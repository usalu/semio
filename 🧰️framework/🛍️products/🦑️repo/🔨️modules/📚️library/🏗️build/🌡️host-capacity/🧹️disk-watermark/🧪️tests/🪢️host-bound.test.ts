import{expect,test}from"bun:test";
import Ajv from"ajv";
import schema from"./🧫️fixtures/🪢️host-bound.schema.json";
import{spawnSync}from"node:child_process";
import cases from"./🧫️fixtures/🪢️host-bound.json";
import{measureDiskWatermarkFactsV1}from"../🔌️real/🟦️.ts";

test("host facts select the least measured free space and inode slots",()=>{
 expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",'import json,sys; print(json.dumps([min((x for x in c["facts"] if x is not None),key=lambda x:x["freeBytes"])["partition"] for c in json.loads(sys.argv[1])]))',JSON.stringify(cases)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.expected.partition));
 for(const row of cases){const paths=row.facts.map((_,i)=>String(i)),got=measureDiskWatermarkFactsV1(paths,path=>row.facts[Number(path)]??undefined);expect(got,row.name).toEqual(row.expected);}
 expect(measureDiskWatermarkFactsV1(["unknown"],()=>undefined)).toBeUndefined();
});
