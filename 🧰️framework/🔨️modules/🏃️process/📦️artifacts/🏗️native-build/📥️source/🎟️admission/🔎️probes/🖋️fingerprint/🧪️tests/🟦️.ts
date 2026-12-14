import {test,expect} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {cargoDiscoveryFingerprintV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};
const root=resolve("/fixture");
const rows=fixture.rows.map(row=>({...row,path:join(root,row.path)})) as Parameters<typeof cargoDiscoveryFingerprintV1>[1];

test("portable discovery facts match independent schema and Python digest",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const result=await cargoDiscoveryFingerprintV1(root,rows,control),moved=await cargoDiscoveryFingerprintV1(resolve("/moved"),fixture.rows.map(row=>({...row,path:join(resolve("/moved"),row.path)})) as typeof rows,control);
 const python=Bun.which("python3")??Bun.which("python");expect(python).toBeTruthy();
 const script="import json,hashlib,sys\nx=json.loads(sys.stdin.read())\nx['rows'].sort(key=lambda row:row['path'].encode('utf-8'))\nprint(hashlib.sha256(json.dumps(x,ensure_ascii=False,separators=(',',':')).encode()).hexdigest())";
 const oracle=spawnSync(python!,["-I","-c",script],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 expect(result?.sha256).toBe(oracle.stdout.trim());expect(moved).toEqual(result);expect(result?.paths).toBe(3);
 expect(result?.rows as unknown).toEqual([...fixture.rows].sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path))));
 expect(Object.isFrozen(result?.rows)).toBe(true);expect(result?.rows.every(Object.isFrozen)).toBe(true);
 expect(await cargoDiscoveryFingerprintV1(root,[...rows].reverse(),control)).toEqual(result);
 expect(await cargoDiscoveryFingerprintV1(root,rows.map(row=>row.kind==="absent"?{...row,kind:"file",digest:"c".repeat(64),bytes:0}:row),control)).not.toEqual(result);
});

test("unrepresentable or conflicting observations are never fingerprinted",async()=>{
 expect(await cargoDiscoveryFingerprintV1(root,[...rows,rows[0]!],control)).toBeUndefined();
 expect(await cargoDiscoveryFingerprintV1(root,[{path:resolve("/foreign/file"),kind:"absent"}],control)).toBeUndefined();
 expect(await cargoDiscoveryFingerprintV1(root,[{path:join(root,"invalid:name"),kind:"absent"}],control)).toBeUndefined();
});
