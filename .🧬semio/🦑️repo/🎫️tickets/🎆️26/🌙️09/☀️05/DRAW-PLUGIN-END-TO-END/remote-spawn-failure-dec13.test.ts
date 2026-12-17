/** 🧪 Spawn refusal must settle as a no-child result. */
import {test,expect} from "bun:test";
const source=process.env.SEMIO_REMOTE_EXECUTOR_TEST_SOURCE!;
const {execute}=await import(source);
test("synchronous invalid spawn returns 127",async()=>{
 const result=await execute([""],{},process.cwd(),1000,new AbortController().signal);
 expect(result.exitCode).toBe(127);
 expect(new TextDecoder().decode(result.stderr)).toContain("Cannot start");
});
