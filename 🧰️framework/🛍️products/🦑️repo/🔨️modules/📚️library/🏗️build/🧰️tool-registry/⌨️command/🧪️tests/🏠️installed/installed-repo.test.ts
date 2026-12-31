/** 🏠️ Contract: the `repo` program installed on this machine answers small tool calls of this checkout itself: exit 0, the tool's own output and no word that its contract with the checkout is stale. It prints one line per call with its duration, the whole last text with its times when a call fails, and one line with the program, the memory floor and the spare memory it calculates with, so one run per machine shows whether the program follows the checkout's policy. Runs on exactly one machine through `repo fleet run --on <origin> test-file <this file>`; without an installed `repo` it fails, it never skips.
 * @see ./🔣️.json
 * @see ../../🚦️admission/🦀️.rs */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync,realpathSync} from "node:fs";
import {hostname} from "node:os";
import {resolve} from "node:path";
import stale from "../../../../🌡️host-capacity/⌨️command/🏃️run/📖️texts/stale-contract.json";
import calls from "./🔣️.json";

const root=resolve(import.meta.dir,...Array.from({length:10},()=>"..")),program=Bun.which("repo"),environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_REPO_SELF_REINSTALL:"off"};
const run=(args:readonly string[])=>{
 if(program===null)throw Error("no installed repo on PATH");
 const began=performance.now(),done=Bun.spawnSync([program,...args],{cwd:root,env:environment,stdin:"ignore",timeout:calls.timeoutMilliseconds});
 return{code:done.exitCode,out:done.stdout.toString(),err:done.stderr.toString(),seconds:Math.round((performance.now()-began)/100)/10};
};

for(const row of calls.rows)test(row.name,()=>{
 const answer=run(row.args),refused=/native-refusal\t[^\n]*\t(\w+)/u.exec(answer.err)?.[1]??"none";
 process.stderr.write(`[installed-repo] ${hostname()} ${row.name}: exit ${answer.code} after ${answer.seconds} s, native refusal ${refused}, ${/\[capacity\] admitted[^\n]*/u.exec(answer.err)?.[0]??"no booking of its own"}\n`);
 if(answer.code!==0)process.stderr.write(`[installed-repo] ${row.name}, what it said:\n${answer.err.slice(-6000)}\n`);
 expect(stale.reasons).not.toContain(refused);
 expect(answer.err).not.toContain(stale.marker);
 expect(answer.code).toBe(0);
 expect(answer.out).toMatch(new RegExp(row.output,"u"));
},calls.timeoutMilliseconds+10_000);

test("the program names the floor it calculates with",()=>{
 const answer=run(["capacity","status","--json","--summary"]),found=JSON.parse(answer.out) as {totalMegabytes:number;floorMegabytes:number;headroomMegabytes:number;availableMegabytes:number};
 process.stderr.write(`[installed-repo] ${hostname()} program ${createHash("sha256").update(readFileSync(realpathSync(program!))).digest("hex").slice(0,8)}: total ${found.totalMegabytes}, floor ${found.floorMegabytes} (${Math.round(found.floorMegabytes*1000/found.totalMegabytes)/10} %), available ${found.availableMegabytes}, answered after ${answer.seconds} s, spare ${found.headroomMegabytes}\n`);
 expect(found.floorMegabytes).toBeGreaterThan(0);
},calls.timeoutMilliseconds+10_000);
