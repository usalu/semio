/** 📏️ Contract: a failure log of the store never exceeds `mirrorLines`: the failure lines of a run leave `mirrorClosingLines` free for the cause and reason lines, a log at exactly the budget stays whole, and a longer one keeps its head and last lines around one counted left-out line, its closing lines last; equal to the shared vectors and an independent Python model.
 * @see ../../🟦️.ts `readyFailureLogV1` @see ./🧪️vectors.json @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import vectors from"./🧪️vectors.json"with{type:"json"};
import{READY_POLICY_V1 as P,readyFailureLogV1}from"../../🟦️.ts";

const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const numbered=(prefix:string,count:number)=>Array.from({length:count},(_,index)=>`${prefix} ${index}`);

test("every failure log of the vectors has the declared length, leaves out the declared lines and equals the Python model",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",here("./🐍️.py"),here("../../🧬️schema/🔣️.json"),here("./🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as string[][];
 vectors.cases.forEach((row,index)=>{
  const log=readyFailureLogV1(numbered("line",row.lines),numbered("closing",row.closing));
  expect(log,row.name).toEqual(model[index]!);
  expect(log.length,row.name).toBe(row.expected.length);expect(log.length,row.name).toBeLessThanOrEqual(P.mirrorLines);
  expect(log.slice(-row.closing),row.name).toEqual(numbered("closing",row.closing));
  const marker=log.find(line=>line.startsWith("[...] "));
  expect(marker===undefined?0:Number(marker.split(" ")[1]),row.name).toBe(row.expected.left);
  if(row.lines>0)expect(log[0],row.name).toBe("line 0");
 });
});

test("the failure lines of a run leave room for the cause and the reason line",()=>{
 expect(P.mirrorClosingLines).toBe(2);
 const lines=numbered("line",P.mirrorLines-P.mirrorClosingLines);
 expect(readyFailureLogV1(lines,["Cause: x / Ursache: x","stage native failed"])).toEqual([...lines,"Cause: x / Ursache: x","stage native failed"]);
});
