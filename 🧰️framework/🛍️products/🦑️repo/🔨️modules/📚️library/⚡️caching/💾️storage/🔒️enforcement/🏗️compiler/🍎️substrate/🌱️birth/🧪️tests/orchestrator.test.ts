/** 🌅️ Law: the orchestrating command births the compiler lane once, after its task dependencies and before any task process spawns; nested task processes carry no original arguments and so never birth. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import spec from "./orchestrator.json" with {type:"json"};

const runtime=readFileSync(new URL("../../../../../../../🏗️build/⌨️command/⚙️runtime/🟦️.ts",import.meta.url),"utf8");
const authority=readFileSync(new URL("../🎟️authority.ts",import.meta.url),"utf8");

test("the orchestrator births the lane once, guarded, between task dependencies and the first spawn",()=>{
 const at=runtime.indexOf(spec.marker);
 expect(at).toBeGreaterThan(-1);expect(runtime.indexOf(spec.marker,at+1)).toBe(-1);
 expect(runtime.indexOf(spec.after[0]!)).toBeLessThan(at);expect(runtime.indexOf(spec.after[1]!,at)).toBeGreaterThan(at);
 const line=runtime.slice(runtime.lastIndexOf("\n",at),runtime.indexOf("\n",at));
 for(const guard of spec.guard)expect(line).toContain(guard);
});

test("only an original command carrying arguments holds birth authority, so nested task processes never birth",()=>{
 expect(authority).toContain('!("arguments"in authority.original)');
});
