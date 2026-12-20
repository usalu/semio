/** 🔎️ Contract: the failure tail of a worker keeps the compiler diagnostics (with their locations) and drops the compiler command lines; it equals the stored vectors and an independent Python oracle.
 * @see ../📐️policy/🟦️.ts, ./failure-tail.py */
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{remoteFailureTailV1}from"../📐️policy/🟦️.ts";
import rows from"./failure-tail.json"with{type:"json"};

test("a failed worker run reports the cause, not its footer or command line",()=>{
 for(const row of rows)expect(remoteFailureTailV1(row.text,row.characters),row.name).toBe(row.tail);
});

test("the tails equal the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./failure-tail.py",import.meta.url)),fileURLToPath(new URL("./failure-tail.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const tails=JSON.parse(done.stdout) as string[];
 expect(tails.length).toBe(rows.length);
 for(const [at,row] of rows.entries())expect(remoteFailureTailV1(row.text,row.characters),row.name).toBe(tails[at]!);
});
