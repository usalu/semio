/** 🛑️ A compile that was ended by a signal is named by it, never reported as a plain exit 1. */
import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {cargoEndStatusV1} from "../../🟦️.ts";

const ended=(script:string)=>new Promise<[number|null,string|null]>(done=>{const child=spawn("sh",["-c",script],{stdio:"ignore"});child.once("close",(code,signal)=>done([code,signal]));});

test("the end of a real process is its exit code or the signal that killed it, with who sent it",async()=>{
 const [exit,none]=await ended("exit 1");
 expect(cargoEndStatusV1(exit,none,undefined)).toBe("1");
 const [zero,quiet]=await ended("exit 0");
 expect(cargoEndStatusV1(zero,quiet,undefined)).toBe("0");
 const [killed,hard]=await ended("kill -9 $$");
 expect(killed).toBeNull();
 expect(cargoEndStatusV1(killed,hard,undefined)).toBe("signal SIGKILL (not sent by this build)");
 const [stopped,soft]=await ended("kill -15 $$");
 expect(cargoEndStatusV1(stopped,soft,"deadline")).toBe("signal SIGTERM (sent by this build after deadline)");
 expect(cargoEndStatusV1(stopped,soft,"abort")).toBe("signal SIGTERM (sent by this build after abort)");
 expect(cargoEndStatusV1(null,null,undefined)).toBe("signal unknown (not sent by this build)");
});
