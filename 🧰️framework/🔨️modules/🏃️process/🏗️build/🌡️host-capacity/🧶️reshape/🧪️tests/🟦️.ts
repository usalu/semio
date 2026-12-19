/** 🧶️ Contract: a request that exceeds what the host can give out is reshaped to fit (fewer jobs, less memory per job), never refused; only a hard floor above the host is. The vectors are shared with the Python oracle and the Rust twin.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {reshapeHostRequestV1,type HostShapeV1} from "../🟦️.ts";

type Row={name:string;limit:number;hard:number;request:HostShapeV1;expected:HostShapeV1|null};
const rows=JSON.parse(readFileSync(new URL("./🧬️vectors.json",import.meta.url),"utf8")) as Row[];

test("the reshaping agrees with every vector of the oracle",()=>{
 for(const row of rows)expect(reshapeHostRequestV1(row.request,row.limit,row.hard)??null,row.name).toEqual(row.expected);
});

test("a reshaped request always fits its limit and keeps its least job",()=>{
 for(const row of rows){
  const shaped=reshapeHostRequestV1(row.request,row.limit,row.hard);
  if(shaped===undefined)continue;
  expect(shaped.fixedMegabytes+shaped.minimumJobs*shaped.perJobMegabytes,row.name).toBeLessThanOrEqual(row.limit);
  expect(shaped.preferredJobs).toBeGreaterThanOrEqual(shaped.minimumJobs);expect(shaped.preferredJobs).toBeLessThanOrEqual(row.request.preferredJobs);
 }
});

test("the stored vectors are what the Python oracle computes from the cases",()=>{
 const python=testPythonV1()??Bun.which("python3")??"python3",done=Bun.spawnSync([python,"-I",fileURLToPath(new URL("../🐍️.py",import.meta.url)),fileURLToPath(new URL("./cases.json",import.meta.url))]);
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 expect(JSON.parse(new TextDecoder().decode(done.stdout))).toEqual(rows);
});
