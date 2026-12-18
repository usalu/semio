import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {DISK_WRITERS_V1} from "../../🟦️.ts";
import {collectMachineBoundsV1,realDiskWritersV1} from "../../🔌️real/🟦️.ts";

/** 🪦️ Contract: the retired overlay volume `~/.lv` is a registered host-relief writer of `repo cache gc`: its image goes while nothing holds it, not only below the emergency floor (a 63 GiB image sat on a volume with 57 GiB free because only the floor collector knew it).
 * @see ../../🔌️real/🟦️.ts */
const roots:string[]=[],fresh=(tag:string)=>{const root=mkdtempSync(join(tmpdir(),tag+"-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the retired overlay volume is a registered host-relief writer with a unique priority and both languages",()=>{
 const row=DISK_WRITERS_V1.find(item=>item.id==="retired-overlay-volume")!;
 expect(row).toBeDefined();
 expect([row.class,row.relief,row.collector,row.command,row.root]).toEqual(["derivable","host","retired-volume","repo cache gc","{home}/.lv"]);
 expect(DISK_WRITERS_V1.filter(item=>item.priority===row.priority).length).toBe(1);
 expect(row.bound.en.length).toBeGreaterThan(10);expect(row.bound.de.length).toBeGreaterThan(10);
});

test("a dry run names the image and keeps it, the collection removes an unmounted image nobody holds",async()=>{
 if(process.platform!=="darwin")return;
 const home=fresh("rv-home"),workspace=fresh("rv-ws"),tmp=fresh("rv-tmp"),image=join(home,".lv.sparseimage");
 writeFileSync(image,"x".repeat(40000));
 const context={workspace,home,tmp,uid:501,environment:{},now:()=>Date.now(),alive:()=>false};
 expect(realDiskWritersV1(context).find(item=>item.row.id==="retired-overlay-volume")!.collect).toBeDefined();
 const dry=await collectMachineBoundsV1({...context,dryRun:true},"en");
 expect(dry.lines.some(line=>line.includes("retired-overlay-volume"))).toBe(true);
 expect(existsSync(image)).toBe(true);
 const done=await collectMachineBoundsV1(context,"de");
 expect(done.freed["retired-overlay-volume"]).toBeGreaterThan(0);
 expect(existsSync(image)).toBe(false);
 expect(done.lines.some(line=>line.includes("retired-overlay-volume"))).toBe(true);
},120000);
