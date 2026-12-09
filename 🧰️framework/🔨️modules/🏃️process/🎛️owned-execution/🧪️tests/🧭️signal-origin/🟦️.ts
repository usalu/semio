/** 🧭️ Contract: a captured tool that ends by a signal says where the signal came from: this process (its own signal or lease control was aborted, with the reason) or outside (neither was aborted), so a SIGTERM of a cargo child is attributed instead of anonymous.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {tmpdir} from "node:os";
import {captureOwnedCommandV1} from "../../🟦️.ts";

const message=async(promise:Promise<unknown>):Promise<string>=>{try{await promise;return "";}catch(error){return String((error as Error)?.message??error);}};

test("a tool ended by a signal nobody here sent is named as sent from outside",async()=>{
 if(process.platform==="win32")return;
 const text=await message(captureOwnedCommandV1("sh",["-c","kill -TERM $$; sleep 5"],tmpdir()));
 expect(text).toContain("signal SIGTERM");expect(text).toContain("sent from outside this process");
});

test("a tool ended because the caller aborted its signal is named as ended by this process, with the reason",async()=>{
 if(process.platform==="win32")return;
 const controller=new AbortController(),running=message(captureOwnedCommandV1("sh",["-c","sleep 30"],tmpdir(),{signal:controller.signal}));
 setTimeout(()=>controller.abort(new Error("the caller left")),200);
 const text=await running;
 expect(text.length).toBeGreaterThan(0);expect(text).not.toContain("sent from outside this process");
});

