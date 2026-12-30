/** ✍️ What `change begin … publish` promises: nothing leaves before publish, publish refuses a missing half, revert keeps both versions, and a forgotten change leaves at its deadline.
 * @see ../✍️change/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictedV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {recoverGroupsV1} from "../🟦️.ts";
import {runChangeV1} from "../✍️change/🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-change-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const run=(root:string,words:string,agent="one",now=1000)=>runChangeV1({root,cwd:root,words:words.split(" "),language:"en",environment:{SEMIO_AGENT_ID:agent},now:()=>now});

test("files are held from begin until publish, which refuses a missing half",()=>{
 const root=temp();write(root,"a/i.ts","export const y=1;\n");
 expect(run(root,"begin a/i.ts").code).toBe(0);
 write(root,"a/i.ts",'import {x} from "./m.ts";\nexport const y=x;\n');
 const refused=run(root,"publish");
 expect([refused.code,refused.lines[0],conflictedV1(root,"a/i.ts")]).toEqual([1,"a/i.ts: missing a/m.ts.",true]);
 expect(run(root,"add a/m.ts").code).toBe(0);
 write(root,"a/m.ts","export const x=1;\n");
 expect([conflictedV1(root,"a/m.ts"),run(root,"publish").code,conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/m.ts")]).toEqual([true,0,false,false]);
 expect(readdirSync(join(root,".cache","f","hints"))).toHaveLength(1);
});

test("each agent has its own change and cannot take another's files",()=>{
 const root=temp();write(root,"a.ts","export {};\n");
 run(root,"begin a.ts","one");
 expect([run(root,"begin a.ts","two").code,run(root,"publish","two").code,run(root,"begin b.ts","one").code]).toEqual([2,2,2]);
 expect(run(root,"status","two").lines[0]).toContain("of one, open (-), 0 min old: a.ts");
});

test("revert puts the begin versions back and keeps what there was",()=>{
 const root=temp();write(root,"a.ts","before\n");
 run(root,"begin a.ts new.ts");write(root,"a.ts","after\n");write(root,"new.ts","new\n");
 const done=run(root,"revert"),folder=done.lines[0]!.split("kept in ")[1]!.slice(0,-1);
 expect([readFileSync(join(root,"a.ts"),"utf8"),existsSync(join(root,"new.ts")),readFileSync(join(root,folder,"a.ts"),"utf8"),readFileSync(join(root,folder,"new.ts"),"utf8")]).toEqual(["before\n",false,"after\n","new\n"]);
 expect(conflictedV1(root,"a.ts")).toBe(false);
});

test("a change nobody ends leaves at its deadline and not earlier",()=>{
 const root=temp();write(root,"a.ts","x\n");
 run(root,"begin a.ts");
 expect(recoverGroupsV1(root,{now:()=>600_000,check:()=>[]})).toEqual([]);
 expect(recoverGroupsV1(root,{now:()=>1000+900_000})).toEqual([]);
 expect(recoverGroupsV1(root,{now:()=>1000+900_000,check:()=>[]}).map(row=>row.action)).toEqual(["finished"]);
 expect([conflictedV1(root,"a.ts"),readFileSync(join(root,"a.ts"),"utf8")]).toEqual([false,"x\n"]);
});

test("an incomplete change stays past its deadline and leaves only by hand with a reason",()=>{
 const root=temp();write(root,"a/i.ts","export const y=1;\n");
 run(root,"begin a/i.ts");write(root,"a/i.ts",'import "./m.ts";\n');
 const late=1000+3_600_000;
 expect(run(root,"status","two",late).lines[0]).toContain("held (missing a/m.ts)");
 expect([conflictedV1(root,"a/i.ts"),run(root,"release","one",late).code,run(root,"release","two",late).code]).toEqual([true,2,2]);
 const done=runChangeV1({root,cwd:root,words:["release"],reason:"half on purpose",language:"de",environment:{SEMIO_AGENT_ID:"one"},now:()=>late});
 expect([done.code,done.lines[0]?.includes("half on purpose"),conflictedV1(root,"a/i.ts")]).toEqual([0,true,false]);
 expect(run(root,"status","one",late).lines.at(-1)).toContain("1 by hand");
});
