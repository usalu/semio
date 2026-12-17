import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import budget from "./budget.json" with {type:"json"};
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

test("generation byte budget follows independent SQLite sums and stays poisoned",()=>{
 using db=new Database(":memory:");for(const row of budget){const session=createNxAuthorizerReadSessionV1(row.limit);for(const bytes of row.charges)try{session.charge(bytes);}catch{}const oracle=db.query("select ? <= ? as accepted").get(row.charges.reduce((a,b)=>a+b,0),row.limit) as {accepted:number};expect(!session.exhausted()).toBe(Boolean(oracle.accepted));expect(!session.exhausted()).toBe(row.accepted);}
});

test("shared concurrent readers charge once and retain the first bytes",async()=>{
 writeFileSync(join(root,"budget.ts"),"12345");const session=createNxAuthorizerReadSessionV1(5),signal=new AbortController().signal;const read=()=>readNxAuthorizerSourceV1(root,"budget.ts",signal);const [a,b]=await withNxAuthorizerReadSessionV1(session,()=>Promise.all([read(),read()]));expect([text(a),text(b),session.exhausted()]).toEqual(["12345","12345",false]);writeFileSync(join(root,"budget.ts"),"other");expect(text(await withNxAuthorizerReadSessionV1(session,read))).toBe("12345");
});
