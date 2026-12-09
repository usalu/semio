/** 🔁️ Law: a typed refusal that carries its own numeric `exitCode` (a retryable capacity deadlock) exits with it at the CLI boundary, also when wrapped as a cause; one without keeps the exit status of its class.
 * @see ../../🟦️.ts reportRepoErrorV1 */
import {expect,test} from "bun:test";
import {reportBoundaryErrorV1} from "../../🟦️.ts";
import {HostCapacityRefusedV1} from "../../../../🌡️host-capacity/📏️decision/🟦️.ts";
import protocol from "../../../../🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
const run=(error:unknown)=>{let code=-1;const lines:string[]=[];reportBoundaryErrorV1(error,{setExitCode:value=>{code=value;},write:line=>{lines.push(line);},environment:{SEMIO_LANGUAGE:"en"}});return {code,lines};};
const retryable=(protocol as any).definitions.Protocol.const.retryableRefusals[0] as string;
const retryableCode=(protocol as any).definitions.Protocol.const.retryableExitCode as number;
test("a retryable capacity refusal exits with the retryable code",()=>{const r=run(new HostCapacityRefusedV1(retryable as any,"deadlock",{en:"deadlock",de:"Verklemmung"}));expect(r.code).toBe(retryableCode);expect(r.lines).toEqual(["deadlock"]);});
test("a wrapped retryable capacity refusal keeps the retryable code",()=>{expect(run(new Error("outer",{cause:new HostCapacityRefusedV1(retryable as any,"deadlock",{en:"deadlock",de:"Verklemmung"})})).code).toBe(retryableCode);});
test("any other capacity refusal keeps its class exit status",()=>{expect(run(new HostCapacityRefusedV1("queueFull" as any,"full",{en:"full",de:"voll"})).code).toBe(1);});
