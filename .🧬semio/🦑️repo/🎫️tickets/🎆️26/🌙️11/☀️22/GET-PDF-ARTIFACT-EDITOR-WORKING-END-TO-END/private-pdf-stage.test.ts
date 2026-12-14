import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import cases from "./private-pdf-stage-cases.json" with {type:"json"};
import {matchesRawDigest} from "./private-pdf-stage.ts";

test("private stage binds raw custody to the actual bytes",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sys,hashlib; print(json.dumps([hashlib.sha256(r['bytes'].encode()).hexdigest()==r['expected'] for r in json.load(sys.stdin)]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.accepted));
 for(const row of cases)expect(matchesRawDigest(createHash("sha256").update(row.bytes).digest("hex"),row.expected)).toBe(row.accepted);
});

test("private evidence has the exact PDF producer and shard roster",async()=>{
 const {validPrivatePdfShape}=await import("./private-pdf-stage.ts"), rows=(await import("./private-proof-cases.json",{with:{type:"json"}})).default;
 const oracle=spawnSync("python3",["-I","-c","import json,sys; print(json.dumps([r['plugin']=='stdio-pdf' and r['raw']==4 and r['shards']==3 for r in json.load(sys.stdin)]))"],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(rows.map(row=>row.valid));
 for(const row of rows)expect(validPrivatePdfShape(row.plugin,row.raw,row.shards)).toBe(row.valid);
});
