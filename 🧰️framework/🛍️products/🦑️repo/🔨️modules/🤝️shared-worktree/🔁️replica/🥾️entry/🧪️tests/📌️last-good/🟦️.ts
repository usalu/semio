/** 📌️ The boot stage keeps the last good code and falls back to it, never to an older sealed code: code that ran for the keep time is copied to `<entry>/last-good`; when the worktree code then fails to start, that copy runs, the state names a bilingual finding, and an older seal is not tried.
 * @see ../../🟨️.mjs `keepLastGoodV1` */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {limitsV1,runBootV1} from "../../🟨️.mjs";

const relative="m",sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const limits={...limitsV1({}),earlyMs:300,readyMs:5000,graceMs:2000,pollMs:20,backoffMs:40,backoffMaxMs:200,refuseMs:60_000,lastGoodMs:400};
const supervisor=(label:string)=>`import {appendFileSync,mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT;\nmkdirSync(join(root,".cache","f","boot"),{recursive:true});\nappendFileSync(join(root,"runs.txt"),"${label}:"+process.env.SEMIO_FLEET_BOOT_SOURCE+"\\n");\nwriteFileSync(join(root,".cache","f","boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n`;
const put=(base:string,text:string)=>{const file=join(base,relative,"🔁️replica","🛟️supervisor","🟦️.ts");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return file;};
const until=async(check:()=>boolean,milliseconds=15_000)=>{const end=Date.now()+milliseconds;while(!check()&&Date.now()<end)await new Promise(done=>setTimeout(done,20));};
const start=(root:string,entry:string)=>{const controller=new AbortController(),lines:string[]=[],finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>undefined,environment:{...process.env},limits,args:["run"],say:line=>lines.push(line)},controller.signal);return{controller,lines,finished};};
const runs=(root:string)=>existsSync(join(root,"runs.txt"))?readFileSync(join(root,"runs.txt"),"utf8").split("\n").filter(Boolean):[];

test("code that ran for the keep time becomes the last good code; when the worktree code then fails, it runs instead of an older seal, with a named bilingual finding",async()=>{
 const base=mkdtempSync(join(tmpdir(),"last-good-")),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const seal=join(entry,"code",sha("old"));put(join(seal,"files"),supervisor("old-seal"));
 writeFileSync(join(seal,"sealed.json"),JSON.stringify({version:1,digest:sha("old"),createdMs:1,moduleRoot:relative,files:[{path:`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,bytes:1,sha256:sha(supervisor("old-seal"))}]}));
 put(root,supervisor("good"));
 try{
  const first=start(root,entry);
  await until(()=>existsSync(join(entry,"last-good","sealed.json")));
  expect(existsSync(join(entry,"last-good","sealed.json"))).toBe(true);
  first.controller.abort();await first.finished;
  put(root,"process.exit(70);\n");
  const second=start(root,entry);
  await until(()=>runs(root).some(line=>line.startsWith("good:last-good")));
  expect(runs(root).some(line=>line.startsWith("old-seal"))).toBe(false);
  const state=JSON.parse(readFileSync(join(entry,"state.json"),"utf8"));
  expect(state.source).toBe("last-good");expect(state.finding.code).toBe("worktree-code-fallback");
  expect(state.finding.en).toContain("last good code");expect(state.finding.de).toContain("zuletzt gute Code");
  second.controller.abort();await second.finished;
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);

test("without a last good code the former order stays: the newest intact seal runs",async()=>{
 const base=mkdtempSync(join(tmpdir(),"no-last-good-")),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const seal=join(entry,"code",sha("old"));put(join(seal,"files"),supervisor("old-seal"));
 writeFileSync(join(seal,"sealed.json"),JSON.stringify({version:1,digest:sha("old"),createdMs:1,moduleRoot:relative,files:[{path:`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,bytes:1,sha256:sha(supervisor("old-seal"))}]}));
 put(root,"process.exit(70);\n");
 try{
  const run=start(root,entry);
  await until(()=>runs(root).some(line=>line.startsWith("old-seal")));
  expect(runs(root).some(line=>line.startsWith("old-seal:snapshot"))).toBe(true);
  run.controller.abort();await run.finished;
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);
