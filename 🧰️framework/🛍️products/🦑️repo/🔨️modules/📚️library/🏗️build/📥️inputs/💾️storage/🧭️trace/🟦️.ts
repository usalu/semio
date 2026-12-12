/** 🧭️ Contract: every decision of the optional publication budget leaves one durable row beside the graph store, so a missing owner record can be explained after the fact, and the trace is rotated at one MiB instead of growing for ever. Equal to an independent CPython reader of the rows.
 * @see ../🟨️.mjs `traceOptionalPublicationV1` */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {traceOptionalPublicationV1} from "../🟨️.mjs";
import fixture from "./🔣️.json";

test("declines and publications are appended as closed rows, equal to an independent reader",()=>{
 const root=mkdtempSync(join(tmpdir(),"optional-trace-"));
 try{
  for(const row of fixture.rows)traceOptionalPublicationV1({store:{root}},row);
  const text=readFileSync(join(root,"optional-trace.jsonl"),"utf8"),model=spawnSync("python3",["-I","-c","import json,sys,collections;rows=[json.loads(l) for l in sys.stdin];print(json.dumps(sorted(collections.Counter(r['outcome']+':'+r.get('reason','') for r in rows).items())))"],{input:text,encoding:"utf8"});
  expect(model.stderr).toBe("");
  expect(JSON.parse(model.stdout)).toEqual(fixture.expected);
  for(const line of text.trim().split("\n")){const row=JSON.parse(line);expect(row.version).toBe(1);expect(typeof row.at).toBe("number");expect(row.pid).toBe(process.pid);}
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a trace past one MiB is rotated to a single backup and a failing trace never throws",()=>{
 const root=mkdtempSync(join(tmpdir(),"optional-trace-"));
 try{
  const file=join(root,"optional-trace.jsonl");
  writeFileSync(file,"x".repeat(1048577));
  traceOptionalPublicationV1({store:{root}},fixture.rows[0]);
  expect(existsSync(file+".1")).toBe(true);
  expect(statSync(file).size).toBeLessThan(2048);
  expect(()=>traceOptionalPublicationV1({store:{root:join(root,"absent","deeper")}},fixture.rows[0])).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
