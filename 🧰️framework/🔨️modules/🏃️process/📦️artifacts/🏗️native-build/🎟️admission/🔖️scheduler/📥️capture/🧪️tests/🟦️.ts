import {test,expect} from "bun:test";
import {Readable} from "node:stream";
import fixture from "./🔣️.json" with {type:"json"};
import {captureSchedulerOutputV1} from "../🟦️.ts";

test("captures Cargo executables and bounded diagnostics",async()=>{const result=await captureSchedulerOutputV1(Readable.from([fixture.stdout.join("\n")+"\n"]),Readable.from([fixture.stderr.join("\n")+"\n"]));expect([...result.executables]).toEqual(fixture.executables);for(const line of fixture.diagnostics)expect(result.diagnostics).toContain(line);expect(result.executableLimitExceeded).toBe(false);});
test("conflicting executable paths cannot be receipted",async()=>{const row=(path:string)=>JSON.stringify({reason:"compiler-artifact",target:{name:"semio-build-scheduler"},executable:path});const result=await captureSchedulerOutputV1(Readable.from([row("/a")+"\n"+row("/b")]),Readable.from([]));expect(result.executableLimitExceeded).toBe(true);});
