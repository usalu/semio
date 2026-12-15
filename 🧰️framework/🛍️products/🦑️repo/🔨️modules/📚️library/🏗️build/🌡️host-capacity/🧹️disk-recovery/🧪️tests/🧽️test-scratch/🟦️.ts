import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {DISK_WRITERS_V1} from "../../🟦️.ts";
import {DISK_BOUNDS_V1} from "../../🧺️bounds/🟦️.ts";
import {collectMachineBoundsV1,realDiskWritersV1} from "../../🔌️real/🟦️.ts";

/** 🧪️ Contract: the scratch folders of the tests (`<workspace>/.cache/scratch`, the disk images of the resize tests among them) are a registered host-relief writer: a folder untouched for a day goes with `repo cache gc` (and so with the reclaim tick of the sidecar), a younger one stays, in both languages. */
const roots:string[]=[],fresh=(tag:string)=>{const root=mkdtempSync(join(tmpdir(),tag+"-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the test scratch is a registered host-relief writer with a unique priority, the repo collector command and both languages",()=>{
 const row=DISK_WRITERS_V1.find(item=>item.id==="test-scratch")!;
 expect(row).toBeDefined();
 expect([row.class,row.relief,row.collector,row.command,row.root]).toEqual(["derivable","host","age-prune","repo cache gc","{workspace}/.cache/scratch"]);
 expect(DISK_WRITERS_V1.filter(item=>item.priority===row.priority).length).toBe(1);
 expect(row.bound.en.length).toBeGreaterThan(10);expect(row.bound.de.length).toBeGreaterThan(10);
 expect(DISK_BOUNDS_V1.testScratch).toEqual({maximumAgeMilliseconds:86400000,keepNewest:0});
});

test("a dry run removes nothing, the collection removes a scratch folder older than a day and keeps a younger one, and `repo cache gc` names it in both languages",async()=>{
 const workspace=fresh("ts-ws"),tmp=fresh("ts-tmp"),now=Date.now(),scratch=join(workspace,".cache","scratch");
 for(const name of["grow-real-old","real-young"]){mkdirSync(join(scratch,name,"m"),{recursive:true});writeFileSync(join(scratch,name,"fixed.dmg"),"x".repeat(20000));}
 const old=new Date(now-2*86400000);
 for(const path of[join(scratch,"grow-real-old","fixed.dmg"),join(scratch,"grow-real-old","m"),join(scratch,"grow-real-old")])utimesSync(path,old,old);
 const context={workspace,home:workspace,tmp,uid:501,environment:{},now:()=>now,alive:()=>false},writer=realDiskWritersV1(context).find(item=>item.row.id==="test-scratch")!;
 expect(await writer.measure()).toBeGreaterThan(0);
 const dry=await collectMachineBoundsV1({...context,dryRun:true},"en");
 expect(dry.lines.some(line=>line.includes("test-scratch"))).toBe(true);
 expect(existsSync(join(scratch,"grow-real-old"))).toBe(true);
 const done=await collectMachineBoundsV1(context,"en");
 expect(done.freed["test-scratch"]).toBeGreaterThan(0);
 expect(existsSync(join(scratch,"grow-real-old"))).toBe(false);
 expect(existsSync(join(scratch,"real-young"))).toBe(true);
 expect((await collectMachineBoundsV1(context,"de")).lines.some(line=>line.includes("test-scratch"))).toBe(true);
});
