import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readNxAuthorizerSourceV1} from "../../🟦️.ts";
import {createNxAuthorizerReadSessionV1,currentNxAuthorizerReadSessionV1,withNxAuthorizerReadSessionV1} from "../🟦️.ts";

const root=mkdtempSync(join(tmpdir(),"read-session-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));
const text=(bytes:Uint8Array)=>Buffer.from(bytes).toString("utf8");

test("inside a session the first read of a file is what every later read gets, however the live file moves; outside it every read is live",async()=>{
 mkdirSync(join(root,"a"));writeFileSync(join(root,"a/x.ts"),"one");const signal=new AbortController().signal,session=createNxAuthorizerReadSessionV1();
 expect(currentNxAuthorizerReadSessionV1()).toBeUndefined();
 const first=await withNxAuthorizerReadSessionV1(session,()=>readNxAuthorizerSourceV1(root,"a/x.ts",signal));
 writeFileSync(join(root,"a/x.ts"),"two");
 const again=await withNxAuthorizerReadSessionV1(session,async()=>{expect(currentNxAuthorizerReadSessionV1()).toBe(session);return readNxAuthorizerSourceV1(root,"a/x.ts",signal);});
 expect([text(first),text(again)]).toEqual(["one","one"]);
 expect(text(await readNxAuthorizerSourceV1(root,"a/x.ts",signal)),"outside a session the file is read live").toBe("two");
 expect(text(await withNxAuthorizerReadSessionV1(createNxAuthorizerReadSessionV1(),()=>readNxAuthorizerSourceV1(root,"a/x.ts",signal))),"another session is another generation").toBe("two");
});
