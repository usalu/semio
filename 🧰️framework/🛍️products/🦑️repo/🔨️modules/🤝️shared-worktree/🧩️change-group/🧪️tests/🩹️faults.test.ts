/** 🩹️ Faults that would leave a hold that never ends, send a set in parts, hold received files or lose a held version, each with the guard's turns on a temporary tree and injected clocks.
 * @see ../🛡️guard/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {conflictedV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {appendGroupEventV1,groupEventsV1,groupHashV1,openGroupsV1,recoverGroupsV1,releaseGroupV1} from "../🟦️.ts";
import {guardLogPathV1,guardMachineV1,guardStateV1,guardTurnV1,type GuardTurnOptionsV1} from "../🛡️guard/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-faults-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const turn=(root:string,state:ReturnType<typeof guardStateV1>,changed:readonly string[],ms:number,more:GuardTurnOptionsV1={})=>guardTurnV1(root,state,changed,typescriptFactsV1,{now:()=>ms,holds:true,...more});
const events=(notices:readonly {event:string}[])=>notices.map(notice=>notice.event);
const rows=(root:string)=>readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8").trim().split("\n").map(line=>JSON.parse(line));

test("a set completed by a file the watcher does not report leaves at the next recheck",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/i.ts",'import d from "./d.json";\nexport default d;\n');
 turn(root,state,["a/i.ts"],1000);
 expect(events(turn(root,state,[],4000))).toEqual(["held"]);
 write(root,"a/d.json","{}\n");
 expect(events(turn(root,state,[],20_000))).toEqual(["completed"]);
 expect(conflictedV1(root,"a/i.ts")).toBe(false);
});

test("a complete set that is edited into an incomplete one is not released by a recovery within the quiet time",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts","export {};\n");
 turn(root,state,["i.ts"],1000);
 write(root,"i.ts",'import "./gone.ts";\n');
 turn(root,state,["i.ts"],2000);
 expect(recoverGroupsV1(root,{now:()=>2500,alive:()=>false})).toEqual([]);
 expect(conflictedV1(root,"i.ts")).toBe(true);
});

test("a set logged as opened before its hold was written is held again by any recovery",()=>{
 const root=temp();
 write(root,"i.ts",'import "./gone.ts";\n');
 const sha=groupHashV1(readFileSync(join(root,"i.ts")));
 appendGroupEventV1(root,{event:"group-opened",group:"g",atMs:1,author:"guard",pid:999_999_999,deadlineMs:2,guard:true,members:[{path:"i.ts",before:sha,after:sha}]});
 recoverGroupsV1(root,{now:()=>5});
 expect(conflictedV1(root,"i.ts")).toBe(true);
});

test("hundreds of received files neither are held nor mark the held sets for a new evaluation",()=>{
 const root=temp(),state=guardStateV1(),theirs=Array.from({length:300},(_,index)=>`t/${index}.ts`),received=(path:string)=>path.startsWith("t/");
 write(root,"i.ts",'import "./gone.ts";\n');
 turn(root,state,["i.ts"],1000,{received});turn(root,state,[],4000,{received});
 for(const path of theirs)write(root,path,"export {};\n");
 let evaluated=0;
 turn(root,state,theirs,5000,{received,stale:()=>{evaluated++;return false;}});
 expect([evaluated,state.pending.size,theirs.filter(path=>conflictedV1(root,path))]).toEqual([0,0,[]]);
});

test("a file judged own while the journal was behind is let go once it is known as received",()=>{
 const root=temp(),state=guardStateV1();
 let known:boolean|undefined;
 const received=()=>known;
 write(root,"i.ts",'import "./gone.ts";\n');
 turn(root,state,["i.ts"],1000,{received});
 expect(events(turn(root,state,[],4000,{received}))).toEqual(["held"]);
 known=true;
 turn(root,state,[],20_000,{received});
 expect([conflictedV1(root,"i.ts"),openGroupsV1(groupEventsV1(root))]).toEqual([false,[]]);
});

test("the own version of a held file is kept when it was edited back before another version displaced it",()=>{
 const root=temp(),state=guardStateV1(),own='import "./gone.ts";\n';
 write(root,"i.ts",own);turn(root,state,["i.ts"],1000);turn(root,state,[],4000);
 write(root,"i.ts",`${own}export const other=1;\n`);turn(root,state,["i.ts"],5000);
 write(root,"i.ts",own);turn(root,state,["i.ts"],6000);
 write(root,"i.ts","export const theirs=1;\n");turn(root,state,["i.ts"],9000,{received:()=>true});
 const[set]=openGroupsV1(groupEventsV1(root));
 releaseGroupV1(root,set!,"group-released",{how:"by-hand",reason:"test"});
 expect(readFileSync(join(root,".cache","f","groups","kept",set!.group,"i.ts"),"utf8")).toBe(own);
});

test("a received version that the journal knew only later never counts as the own one that is kept",()=>{
 const root=temp(),state=guardStateV1(),own='import "./gone.ts";\n';
 let known:boolean|undefined;
 const received=()=>known;
 write(root,"i.ts",own);turn(root,state,["i.ts"],1000,{received});turn(root,state,[],4000,{received});
 write(root,"i.ts","export const theirs=1;\n");turn(root,state,["i.ts"],9000,{received});
 known=true;
 expect(events(turn(root,state,[],30_000,{received}))).toEqual(["displaced"]);
 const[set]=openGroupsV1(groupEventsV1(root));
 releaseGroupV1(root,set!,"group-released",{how:"by-hand",reason:"test"});
 expect(readFileSync(join(root,".cache","f","groups","kept",set!.group,"i.ts"),"utf8")).toBe(own);
});

test("a cycle above the maximum stays held in parts and does not stop the other sets from being held",()=>{
 const root=temp(),state=guardStateV1(),names=Array.from({length:257},(_,index)=>`c/${index}.ts`);
 names.forEach((name,index)=>write(root,name,`import "./${(index+1)%257}.ts";\n`));
 write(root,"i.ts",'import "./gone.ts";\n');
 turn(root,state,[...names,"i.ts"],1000);
 turn(root,state,[],4000);
 expect([names.filter(name=>!conflictedV1(root,name)),conflictedV1(root,"i.ts")]).toEqual([[],true]);
 expect(openGroupsV1(groupEventsV1(root)).every(group=>group.state==="held"&&group.members.length<=256)).toBe(true);
},30_000);

test("an observing machine logs every set that would leave or wait, with its id, members, machine and the reason of each missing name",()=>{
 const root=temp(),state=guardStateV1(),observe={holds:false,received:(path:string)=>false};
 write(root,"a/m.ts","export const x=1;\n");write(root,"a/i.ts",'import {x,later} from "./m.ts";\nimport "./gone.ts";\n');write(root,"ok.ts","export {};\n");
 turn(root,state,["a/i.ts","ok.ts"],1000,observe);
 turn(root,state,[],4000,observe);
 const found=rows(root);
 expect(found.map(row=>row.event).sort()).toEqual(["would-hold","would-leave"]);
 const held=found.find(row=>row.event==="would-hold"),left=found.find(row=>row.event==="would-leave");
 expect([held.machine,held.members,typeof held.set,held.missing.map((row:{name:string;reason:string})=>[row.name,row.reason]).sort()]).toEqual([guardMachineV1(),["a/i.ts"],"string",[["a/gone.ts","absent"],["a/m.ts (later)","missing-export"]]]);
 expect([left.members,left.missing]).toEqual([["ok.ts"],[]]);
 const fits=new Ajv({strict:false}).addSchema({definitions:schema.definitions},"g");
 expect(found.map(row=>fits.validate("g#/definitions/GuardRow",row))).toEqual([true,true]);
});

