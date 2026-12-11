/** 🔁️ Contract: the TypeScript client re-execs the original command line in the binary of the current generation exactly once, never when opted out, never without a published command line, and its protocol names equal those of the native door.
 * @see ../../🎫️gate/🔁️reexec/🟦️.ts */
import {expect,test} from "bun:test";
import {hostInstallRootV1,hostReexecPlanV1,reexecOutdatedV1} from "../../🎫️gate/🔁️reexec/🟦️.ts";
import layouts from "./🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import native from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json";

const protocol=schema.definitions.Protocol.const,generation="a".repeat(64),root="/store",read=()=>JSON.stringify({generation});
const environment={[native.argvEnvironment]:JSON.stringify(["cargo","check"])};

test("the protocol names equal the native door's",()=>{
 expect(protocol.reexecEnvironment).toBe(native.attempted);
});

test("the plan runs the published command line in the current generation with the counter raised",()=>{
 const plan=hostReexecPlanV1(environment,root,()=>true,read)!;
 expect(plan.binary).toContain(generation);
 expect(plan.args).toEqual(["cargo","check"]);
 expect(plan.environment[protocol.reexecEnvironment]).toBe("1");
});

test("the loop guard, the opt-out, a missing command line and a missing binary give no plan",()=>{
 expect(hostReexecPlanV1({...environment,[protocol.reexecEnvironment]:"1"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({...environment,SEMIO_REPO_SELF_REINSTALL:"off"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({[native.argvEnvironment]:"[1]"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1(environment,root,()=>false,read)).toBeUndefined();
 expect(reexecOutdatedV1({},undefined)).toBeUndefined();
});

test("a plan runs to its end and returns the exit status of the new binary",()=>{
 const plan={binary:process.execPath,args:["-e","process.exit(7)"],environment:process.env};
 expect(reexecOutdatedV1(process.env,plan)).toBe(7);
});

test("the installation root of each platform follows the native door's layout",()=>{
 for(const row of layouts.cases)expect(hostInstallRootV1(row.platform as NodeJS.Platform,row.environment,row.home),row.name).toBe(row.root??undefined);
});
