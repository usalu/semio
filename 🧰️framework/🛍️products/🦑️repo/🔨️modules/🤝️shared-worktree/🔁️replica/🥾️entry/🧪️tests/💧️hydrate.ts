/** 💧️ An incomplete worktree heals without an operator: the boot stage puts the files the worktree lacks in place from an intact sealed code, behind the receive-only marker, and the code of the worktree starts again; the plain lines of the attempts are readable through the gate.
 * @see ../🟨️.mjs `hydrateWorktreeV1` */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {attemptsTextV1,donorDirectoriesV1,hydrateWorktreeV1,incompleteWorktreeV1,limitsV1,notesV1,runBootV1} from "../🟨️.mjs";

setDefaultTimeout(60_000);
const scratch:string[]=[],relative="m",sha=(text:string|Uint8Array)=>createHash("sha256").update(text).digest("hex");
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`hydrate-${label}-`));scratch.push(path);return path;};
const put=(base:string,path:string,text:string)=>{const file=join(base,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const until=async(check:()=>boolean,milliseconds=20_000)=>{const end=Date.now()+milliseconds;while(!check()&&Date.now()<end)await new Promise(done=>setTimeout(done,20));};
const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Hydration"} as object);

const supervisor=(label:string)=>`import {appendFileSync,mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot");\nmkdirSync(boot,{recursive:true});\ntry{await import("../../needed.ts");}catch(error){console.error("needed.ts is missing");writeFileSync(join(boot,"start-failure.json"),JSON.stringify({version:1,atMs:Date.now(),reason:"module does not load: "+String(error.message)}));process.exit(70);}\nappendFileSync(join(root,"runs.txt"),"${label}:"+process.env.SEMIO_FLEET_BOOT_SOURCE+"\\n");\nwriteFileSync(join(boot,"ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n`;
const seal=(entry:string,digest:string,files:Record<string,string>,createdMs=1)=>{
 const directory=join(entry,"code",digest),rows=Object.entries(files).map(([path,text])=>{put(join(directory,"files"),path,text);return {path,bytes:Buffer.byteLength(text),sha256:sha(text)};});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:relative,files:rows}));
 return directory;
};
const runs=(root:string)=>existsSync(join(root,"runs.txt"))?readFileSync(join(root,"runs.txt"),"utf8").split("\n").filter(Boolean):[];
const limits={...limitsV1({}),earlyMs:300,readyMs:5000,graceMs:2000,pollMs:20,backoffMs:40,backoffMaxMs:200,refuseMs:60_000,lastGoodMs:0,stepMs:10_000};

test("a start failure that says files are missing is an incomplete worktree, any other failure is code in flux",()=>{
 for(const text of ["module 🖼️fixed-images/📜️script.ts does not load: Cannot find module '../../🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts' imported from C:\\semio\\x.ts","ERR_MODULE_NOT_FOUND: x","ENOENT: no such file or directory, open 'a'","Cannot find package 'x'"])expect(incompleteWorktreeV1(text),text).toBe(true);
 for(const text of ["Export named 'nativeDirectoryRefreshAgeV1' not found in module 'x'","SyntaxError: Unexpected token","TypeError: x is not a function","",undefined])expect(incompleteWorktreeV1(text),String(text)).toBe(false);
});

test("hydrating fills in only what is missing, never replaces or follows a file that is there, refuses a tampered or unsafe row and stops at its deadline",()=>{
 const base=temp("pure"),root=join(base,"wt"),directory=join(base,"code","seal");
 const files={[`${relative}/a.ts`]:"A\n",[`${relative}/deep/b.ts`]:"B\n",[`${relative}/kept.ts`]:"sealed\n",[`${relative}/link.ts`]:"sealed\n"};
 seal(base,"seal",files);
 const rows=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8")) as {files:{path:string;bytes:number;sha256:string}[]};
 rows.files.push({path:`${relative}/../escape.ts`,bytes:1,sha256:sha("x")},{path:".cache/f/health.json",bytes:1,sha256:sha("x")},{path:`${relative}/tampered.ts`,bytes:3,sha256:sha("original")});
 put(directory,`files/${relative}/tampered.ts`,"changed");
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({...JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8")),files:rows.files}));
 put(root,`${relative}/kept.ts`,"mine\n");
 symlinkSync(join(base,"nowhere"),join(root,relative,"link.ts"));
 const result=hydrateWorktreeV1({root,directory});
 expect(result).toEqual({created:2,present:2,refused:3,partial:false});
 expect(validate(result)).toBe(true);
 expect(readFileSync(join(root,relative,"a.ts"),"utf8")).toBe("A\n");expect(readFileSync(join(root,relative,"deep","b.ts"),"utf8")).toBe("B\n");
 expect(readFileSync(join(root,relative,"kept.ts"),"utf8")).toBe("mine\n");expect(lstatSync(join(root,relative,"link.ts")).isSymbolicLink()).toBe(true);
 expect(existsSync(join(base,"escape.ts"))).toBe(false);expect(existsSync(join(root,relative,"tampered.ts"))).toBe(false);expect(existsSync(join(root,".cache"))).toBe(false);
 expect(hydrateWorktreeV1({root,directory})).toEqual({created:0,present:4,refused:3,partial:false});
 const later=temp("deadline"),laterRoot=join(later,"wt");seal(later,"seal",files);
 expect(hydrateWorktreeV1({root:laterRoot,directory:join(later,"code","seal"),deadlineMs:0,now:()=>1})).toEqual({created:0,present:0,refused:0,partial:true});
});

test("an incomplete worktree is healed from the sealed code before the boot stage falls back: the receive-only marker comes first, the missing file is put in place, and the worktree code runs, not the seal",async()=>{
 const base=temp("boot"),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const supervisorText=supervisor("code"),path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`;
 put(root,path,supervisorText);
 seal(entry,sha("seal"),{[path]:supervisorText,[`${relative}/needed.ts`]:"export const needed=1;\n"});
 const controller=new AbortController(),lines:string[]=[],finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>undefined,environment:{...process.env},limits,args:["run"],say:line=>lines.push(line)},controller.signal);
 try{
  await until(()=>runs(root).length>0);
  expect(runs(root)).toEqual(["code:worktree"]);
  expect(readFileSync(join(root,relative,"needed.ts"),"utf8")).toBe("export const needed=1;\n");
  expect(JSON.parse(readFileSync(join(root,".cache","f","boot","rebaseline.json"),"utf8"))).toMatchObject({by:"boot-hydrate",reason:"incomplete-worktree"});
  expect(lines.some(line=>line.includes("lacked 1 files")&&line.includes("fehlten 1 Dateien"))).toBe(true);
  const notes=readFileSync(join(entry,"notes.txt"),"utf8");
  expect(notes).toContain("lacked 1 files");expect(notes).toContain("fehlten 1 Dateien");expect(notes.split("\n")[0]).toMatch(/^\d{4}-\d\d-\d\dT/u);
  const attempts=readFileSync(join(entry,"attempts.txt"),"utf8");
  expect(attempts).toContain("worktree");expect(attempts).toContain("exit 70");expect(attempts).toContain("needed.ts is missing");
 }finally{controller.abort();await finished;}
});

test("a worktree that lacks nothing the seal holds, or whose failure is code in flux, is not touched: the seal runs as before and no marker appears",async()=>{
 const base=temp("flux"),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,broken="process.exit(70);\n",good=supervisor("seal");
 put(root,path,broken);put(root,`${relative}/needed.ts`,"export const needed=1;\n");
 seal(entry,sha("seal"),{[path]:good,[`${relative}/needed.ts`]:"export const needed=1;\n",[`${relative}/extra.ts`]:"x\n"});
 const controller=new AbortController(),finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>undefined,environment:{...process.env},limits,args:["run"],say:()=>{}},controller.signal);
 try{
  await until(()=>runs(root).length>0);
  expect(runs(root)).toEqual(["seal:snapshot"]);
  expect(existsSync(join(root,relative,"extra.ts"))).toBe(false);expect(existsSync(join(root,".cache","f","boot","rebaseline.json"))).toBe(false);
 }finally{controller.abort();await finished;}
});

test("the attempts are plain lines, newest last, with the last output lines indented, bounded in count and length",()=>{
 const rows=Array.from({length:9},(_,index)=>({atMs:1_800_000_000_000+index,source:"worktree",digest:index%2===0?null:"a".repeat(64),outcome:`early: exit ${index}`,tail:["one","two"]}));
 const lines=attemptsTextV1(rows).trimEnd().split("\n");
 expect(lines.length).toBe(6*3);
 expect(lines[0]).toBe("2027-01-15T08:00:00.003Z worktree aaaaaaaaaaaa early: exit 3");
 expect(lines[1]).toBe("  one");
 expect(lines.at(-3)).toBe("2027-01-15T08:00:00.008Z worktree - early: exit 8");
 expect(attemptsTextV1([{atMs:1,source:"store",digest:"b".repeat(64),outcome:"x".repeat(900),tail:["y".repeat(900)]}]).split("\n").every(line=>line.length<=402)).toBe(true);
});

test("the notes keep the newest lines with their time, squeeze white space, cut long lines and never fail the stage",()=>{
 const entry=temp("notes"),said:string[]=[];
 const note=notesV1(entry,line=>said.push(line),3,()=>1_800_000_000_000);
 for(const line of ["one","two\n  lines","x".repeat(900),"four"])note(line);
 expect(said).toEqual(["one","two\n  lines","x".repeat(900),"four"]);
 const lines=readFileSync(join(entry,"notes.txt"),"utf8").trimEnd().split("\n");
 expect(lines).toEqual(["2027-01-15T08:00:00.000Z two lines",`2027-01-15T08:00:00.000Z ${"x".repeat(600)}`,"2027-01-15T08:00:00.000Z four"]);
 expect(()=>notesV1(join(entry,"missing","deeper","\0"),undefined)("still fine")).not.toThrow();
});

test("a code of the store is fetched with the bytes the machine already holds: a file the store no longer has is taken from a local seal with the same hash, so the pinned code starts although only a handful of files come over the share",async()=>{
 const base=temp("donor"),root=join(base,"wt"),entry=join(base,"entry"),store=join(base,"store");
 mkdirSync(entry,{recursive:true});
 const path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,needed="export const needed=1;\n",fresh=supervisor("fresh");
 put(root,path,"process.exit(70);\n");
 seal(entry,sha("old"),{[path]:supervisor("old"),[`${relative}/needed.ts`]:needed},1);
 const digest=sha("pinned"),directory=join(store,"v1","bootstrap","code",digest);
 put(join(directory,"files"),path,fresh);
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:5,moduleRoot:relative,files:[{path,bytes:Buffer.byteLength(fresh),sha256:sha(fresh)},{path:`${relative}/needed.ts`,bytes:Buffer.byteLength(needed),sha256:sha(needed)}]}));
 put(store,"v1/bootstrap/event-pins.json",JSON.stringify({version:1,pins:{"1":digest}}));
 expect(donorDirectoriesV1(root,entry).map(donor=>donor.rows.size)).toEqual([2]);
 const controller=new AbortController(),finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>store,environment:{...process.env},limits,args:["run"],say:()=>{}},controller.signal);
 try{
  await until(()=>runs(root).length>0);
  expect(runs(root)).toEqual(["fresh:store"]);
  expect(readFileSync(join(entry,"code",digest,"files",relative,"needed.ts"),"utf8")).toBe(needed);
 }finally{controller.abort();await finished;}
});

test("a donor whose bytes differ from the hash is not trusted: the file then comes from the store, and a store that does not have it either leaves the code unfetched",async()=>{
 const base=temp("donor-bad"),root=join(base,"wt"),entry=join(base,"entry"),store=join(base,"store");
 mkdirSync(entry,{recursive:true});
 const path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,needed="export const needed=1;\n",fresh=supervisor("fresh");
 put(root,path,"process.exit(70);\n");
 const donor=seal(entry,sha("old"),{[path]:supervisor("old"),[`${relative}/needed.ts`]:needed},1);
 writeFileSync(join(donor,"files",relative,"needed.ts"),"tampered\n");
 const digest=sha("pinned"),directory=join(store,"v1","bootstrap","code",digest);
 put(join(directory,"files"),path,fresh);
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:5,moduleRoot:relative,files:[{path,bytes:Buffer.byteLength(fresh),sha256:sha(fresh)},{path:`${relative}/needed.ts`,bytes:Buffer.byteLength(needed),sha256:sha(needed)}]}));
 put(store,"v1/bootstrap/event-pins.json",JSON.stringify({version:1,pins:{"1":digest}}));
 const controller=new AbortController(),lines:string[]=[],finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>store,environment:{...process.env},limits,args:["run"],say:line=>lines.push(line)},controller.signal);
 try{
  await until(()=>lines.some(line=>line.includes("could not be fetched")));
  expect(runs(root)).toEqual([]);expect(existsSync(join(entry,"code",digest))).toBe(false);
 }finally{controller.abort();await finished;}
});
