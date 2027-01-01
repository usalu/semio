/** 🔌️ A switch that is on refuses the verbs that promise a gate as long as the caller hands over no journal; the ways out stay open, and with the switch off nothing changes.
 * @see ../✍️change/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {runChangeCommandV1,type ChangeRequestV1} from "../✍️change/🟦️.ts";
import {GUARD_SWITCH_PATH_V1} from "../🛡️guard/🎚️switch/🟦️.ts";
import {groupEventsV1,groupTextV1,openGroupsV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const world=(mode:string):string=>{
 const root=mkdtempSync(join(tmpdir(),"group-gate-"));scratch.push(root);
 for(const[path,text]of[[GUARD_SWITCH_PATH_V1,JSON.stringify({mode,machines:["*"]})],["a.txt","one\n"]] as const){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 return root;
};
const run=(root:string,words:readonly string[],language:"en"|"de"="en",journal?:ChangeRequestV1["journal"])=>runChangeCommandV1({root,cwd:root,words,language,environment:{SEMIO_AGENT_ID:"one"},reason:"trial",now:()=>1000,...journal===undefined?{}:{journal}});
const state={state:"passed",reason:"passed",problems:[]} as const,journal={refresh:async()=>{},received:()=>false,compile:{peek:()=>state,known:()=>state,settle:async()=>state,changed:()=>{},stop:()=>{}}} as unknown as NonNullable<ChangeRequestV1["journal"]>;

test.each(["asked","hold"])("mode %s without a journal: begin, add and publish refuse in both languages and hold nothing",async mode=>{
 const root=world(mode);
 for(const words of [["begin","a.txt"],["add","a.txt"],["publish"]])for(const language of ["en","de"] as const)expect(await run(root,words,language)).toEqual({code:2,lines:[groupTextV1("changeWithoutGate")[language]]});
 expect(openGroupsV1(groupEventsV1(root))).toEqual([]);
});

test("the ways out stay open without a journal",async()=>{
 const root=world("asked");
 expect((await run(root,["begin","a.txt"],"en",journal)).code).toBe(0);
 expect((await run(root,["status"])).code).toBe(0);
 expect((await run(root,["release"])).code).toBe(0);
 expect(openGroupsV1(groupEventsV1(root))).toEqual([]);
});

test.each(["off","observe"])("mode %s: nothing changes without a journal",async mode=>{
 const root=world(mode);
 expect((await run(root,["begin","a.txt"])).code).toBe(0);
 expect(openGroupsV1(groupEventsV1(root)).length).toBe(1);
});
