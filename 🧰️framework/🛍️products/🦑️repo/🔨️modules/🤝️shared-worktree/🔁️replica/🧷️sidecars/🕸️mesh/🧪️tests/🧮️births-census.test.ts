import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshDiskCensusV1} from "../🟨️.mjs";

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

test("the census counts as retained births only the partitions that collector removes, never the images counted elsewhere",()=>{
 const home=mkdtempSync(join(tmpdir(),"births-census-"));scratch.push(home);
 const entry=join(home,"entry"),worktree=join(home,"wt"),cache=join(worktree,".cache","b"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:join(home,"mesh"),XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const put=(folder:string,file:string,bytes:number)=>{mkdirSync(join(cache,folder),{recursive:true});writeFileSync(join(cache,folder,file),Buffer.alloc(bytes,1));};
 put("d","fixed.dmg",4<<20);put("r","unit",2<<20);put("birth-aaaa","data",1<<20);put("torn-bbbb","data",1<<20);put("p-stranded-17","data",1<<20);
 const rows=Object.fromEntries(meshDiskCensusV1("macos",environment,20_000).map(row=>[row.name,row]));
 expect(rows["build-images"]!.files).toBe(1);
 expect(rows["retained-births"]!.files).toBe(3);
 expect(rows["retained-births"]!.partial).toBe(false);
 if(process.platform!=="win32"&&existsSync("/usr/bin/du")){
  const du=spawnSync("/usr/bin/du",["-skc",join(cache,"birth-aaaa"),join(cache,"torn-bbbb"),join(cache,"p-stranded-17")],{encoding:"utf8"}).stdout.trim().split("\n").at(-1)!;
  expect(rows["retained-births"]!.bytes).toBe(Number.parseInt(du,10)*1024);
 }
});
