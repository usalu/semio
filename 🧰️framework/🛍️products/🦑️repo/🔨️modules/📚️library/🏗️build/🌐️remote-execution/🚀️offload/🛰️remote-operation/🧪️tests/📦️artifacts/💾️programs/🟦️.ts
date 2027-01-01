/** 💾️ Contract: a carried native build returns exactly the programs Cargo names as executables of the requested packages, as the independent Python oracle reads them from the same report.
 * @see ../../../📦️artifacts/🟦️.ts, ./🐍️.py */
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{expect,test}from"bun:test";
import{cargoProgramArtifactsV1}from"../../../📦️artifacts/🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

test("the programs of every case equal the independent Python oracle",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=JSON.parse(run.stdout) as {source:string;path:string}[][];
 expect(rows.map(row=>row.length)).toEqual([2,1,0,1,0]);
 for(const [at,item] of vectors.cases.entries())expect(cargoProgramArtifactsV1(item.lines.join("\n"),item.packages,item.configuration) as unknown,item.name).toEqual(rows[at]);
});
