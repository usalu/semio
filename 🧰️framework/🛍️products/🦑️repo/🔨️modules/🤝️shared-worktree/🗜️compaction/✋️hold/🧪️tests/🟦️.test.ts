/** 🧪️ The hold of the compaction: its vectors here and in Python, an invented store that stays untouched while held, and the real start script in front of a stand-in for older sealed code.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {appendEventsV1,blobPathV1,formatHlcV1,storeBlobV1} from "../../../📒️journal/🟦️.ts";
import {compactV1,fleetCompactV1} from "../../../🔁️replica/🟦️.ts";
import {compactionDefaultsV1,withCompactionLockV1} from "../../🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {COMPACTION_HELD_EXIT_V1,COMPACTION_HOLD_PATH_V1,CompactionHeldV1,compactionHoldV1,judgeCompactionHoldV1} from "../🟦️.ts";
import {releasedWorktreeV1} from "./🧰️released.ts";
import schema from "../🧬️schema/🔣️.json";
import live from "../🔣️.json";
import vectors from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"compaction-hold-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const module=resolve(import.meta.dir,"../../..");
const valid=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema as never).validate(value);
const files=(root:string):string[]=>readdirSync(root,{recursive:true,withFileTypes:true}).filter(item=>item.isFile()).map(item=>{const file=join(item.parentPath,item.name);return `${file.slice(root.length)} ${statSync(file).mtimeMs} ${createHash("sha256").update(readFileSync(file)).digest("hex")}`;}).sort();

test("the switch and the vectors fit the schema",()=>{expect([valid("Hold",live),valid("Vectors",vectors)]).toEqual([[],[]]);});
test.each(vectors.cases)("judges $id",row=>{
 const hold=judgeCompactionHoldV1(row.text??undefined);
 expect([hold!==undefined,row.held?hold!.since!==null:true]).toEqual([row.held,row.held?row.stated:true]);
 if(hold!==undefined)expect(hold.line).toMatch(/is held.*Nothing was removed.*angehalten.*Es wurde nichts entfernt/u);
});
test("the Python oracle agrees",()=>{
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"});
 expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.cases.length,failures:[]}]);
});
test("no worktree and an empty worktree hold",()=>{expect([compactionHoldV1(undefined)?.since,compactionHoldV1(temp())?.since]).toEqual([null,null]);});

test("held, an old unreferenced content, journal and snapshots stay byte for byte; released, the content goes",async()=>{
 const store=temp(),source=temp(),old=new Date(Date.now()-40*86_400_000);
 const put=async(name:string):Promise<string>=>{const file=join(source,name);writeFileSync(file,name);const made=await storeBlobV1(store,"a",file),at=blobPathV1(store,made.sha256);utimesSync(at,old,old);return made.sha256;};
 const kept=await put("kept"),loose=await put("uploaded, never published"),place=(sha:string):string=>blobPathV1(store,sha);
 await appendEventsV1(store,"a",[{version:1,hlc:formatHlcV1({ms:old.getTime(),counter:0},"a"),operation:"put",path:"kept.txt",sha256:kept,bytes:4,executable:false,base:null}]);
 const before=files(store),held=temp();
 for(const worktree of [undefined,held]){
  await expect(compactV1(store,"a",14,undefined,()=>{},Date.now,{collectBlobs:true,...worktree===undefined?{}:{worktree}})).rejects.toBeInstanceOf(CompactionHeldV1);
  await expect(fleetCompactV1(store,"a",compactionDefaultsV1,"apply",undefined,()=>{},Date.now,worktree===undefined?{}:{worktree})).rejects.toBeInstanceOf(CompactionHeldV1);
 }
 expect((await fleetCompactV1(store,"a",compactionDefaultsV1,"plan")).skipped).toBe("nosnapshot");
 expect(files(store)).toEqual(before);
 expect((await compactV1(store,"a",14,undefined,()=>{},Date.now,{collectBlobs:true,worktree:releasedWorktreeV1()})).blobs).toBe(1);
 expect([existsSync(place(kept)),existsSync(place(loose))]).toEqual([true,false]);
});

test("a lock dated ahead keeps every machine out until two hours after its date",async()=>{
 const store=temp(),lock=join(store,"v1","compaction.lock"),ahead=new Date(Date.now()+86_400_000);
 mkdirSync(lock,{recursive:true});utimesSync(lock,ahead,ahead);
 expect(await withCompactionLockV1(store,"a",async()=>1)).toBeUndefined();
 expect(await withCompactionLockV1(store,"a",async()=>1,()=>ahead.getTime()+3*3_600_000)).toEqual({value:1});
});

test("the start script stops a compaction before the supervisor chooses any code, and lets everything else through",()=>{
 const root=temp(),at=(...path:string[]):string=>join(root,...COMPACTION_HOLD_PATH_V1.split("/").slice(0,-3),...path),put=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 const script=at("🔁️replica","📜️script.ts"),hold=at("🗜️compaction","✋️hold","🟦️.ts"),state=join(root,...COMPACTION_HOLD_PATH_V1.split("/"));
 put(at("🔁️replica","🛟️supervisor","🟦️.ts"),"export async function scriptMainV1(argv:readonly string[]):Promise<number>{process.stdout.write(\"older code ran \"+argv.join(\" \"));return 0;}\n");
 mkdirSync(dirname(hold),{recursive:true});copyFileSync(join(module,"🔁️replica","📜️script.ts"),script);copyFileSync(join(module,"🗜️compaction","✋️hold","🟦️.ts"),hold);
 const run=(...words:string[])=>{const ran=spawnSync(process.execPath,[script,...words],{encoding:"utf8",env:{...process.env,SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_ENTRY_DIR:temp()}});return [ran.status,ran.stdout,/is held.*angehalten/u.test(ran.stderr)];};
 const stopped=[COMPACTION_HELD_EXIT_V1,"",true],removing=[["compact"],["compact","--collect-blobs"],["compaction","--apply"]];
 for(const words of removing)expect(run(...words)).toEqual(stopped);
 put(state,JSON.stringify(live));
 for(const words of removing)expect(run(...words)).toEqual(stopped);
 for(const words of [["compaction","--plan"],["status"]])expect(run(...words)).toEqual([0,"older code ran "+words.join(" "),false]);
 releasedWorktreeV1(root);
 for(const words of removing)expect(run(...words)).toEqual([0,"older code ran "+words.join(" "),false]);
 rmSync(hold);
 for(const words of removing)expect(run(...words)).toEqual(stopped);
},60_000);
