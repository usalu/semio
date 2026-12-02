/** 🎯️ Contract: a moved path forgets exactly the owners whose rows name it, and the owners that read a listing only when a member entry (name or type) of that listing changed; non-member files, the mtime of a directory and the root listing never forget an owner that does not name them, and the taxonomy and the build policy forget every owner. The case table is language-agnostic and an independent Python implementation produces the same answers.
 * @see ../🟦️.ts
 * @see ../../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import picomatch from "picomatch";
import {createPathRowMatcherV1,createTakenMemoV1} from "../../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {createMovedScopeV1,movedScopeV1,type ListedEntryV1} from "../🟦️.ts";
import table from "./🔣️.json";

type Case={name:string;after:Record<string,Record<string,string>|null>;moved:string[];forgotten:string[]};
type State=Record<string,Record<string,string>|null>;

const oracle=picomatch([`**/{${table.member.basenames.join(",")}}`,...table.member.suffixes.map(suffix=>`**/*${suffix}`)],{dot:true});
const member=(path:string)=>oracle(path.replace(/^\//u,""));
const entries=(state:State,directory:string):readonly ListedEntryV1[]=>{
 const listing=state[directory];if(listing===null||listing===undefined)throw Object.assign(Error("missing"),{code:"ENOENT"});
 return Object.entries(listing).map(([name,type])=>({name,type:type as ListedEntryV1["type"]}));
};

const forgottenNames=async(testCase:Case,scoped:boolean):Promise<string[]>=>{
 const state:State=structuredClone(table.before),scope=createMovedScopeV1({member,list:directory=>entries(state,directory),globalSuffixes:table.globalSuffixes});
 const memo=createTakenMemoV1({holds:()=>true,retain:()=>undefined,scope});
 for(const[name,rows]of Object.entries(table.owners))memo.remember(name,{key:"k",project:{name},rows});
 Object.assign(state,structuredClone(testCase.after));
 memo.evictReferencing(testCase.moved,{exact:!scoped});
 const kept=new Set((await memo.replay(Object.keys(table.owners).map(name=>({name,key:"k"})))).map(owner=>owner.name));
 return Object.keys(table.owners).filter(name=>!kept.has(name)).sort();
};

for(const testCase of table.cases as Case[])test(testCase.name,async()=>{expect(await forgottenNames(testCase,true)).toEqual([...testCase.forgotten].sort());});

test("the independent Python implementation forgets the same owners for every case",async()=>{
 const script=[
  "import json,sys,fnmatch",
  "d=json.load(sys.stdin);out=[]",
  "def member(p):",
  " b=p.rsplit('/',1)[-1]",
  " return b in d['member']['basenames'] or any(b.endswith(s) for s in d['member']['suffixes'])",
  "def sig(state,dr):",
  " l=state.get(dr)",
  " if l is None:return '!'",
  " return sorted(n+':'+t for n,t in l.items() if t in ('d','l') or member(dr+'/'+n))",
  "for c in d['cases']:",
  " state=json.loads(json.dumps(d['before']));state.update(c['after'])",
  " glob=any(m.replace(chr(92),'/').endswith(s) for m in c['moved'] for s in d['globalSuffixes'])",
  " dirs={x for m in c['moved'] for x in (m,m[:m.rfind('/')])}",
  " changed={x for x in dirs if sig(d['before'],x)!=sig(state,x)}",
  " gone=[]",
  " for o,rows in d['owners'].items():",
  "  hit=glob",
  "  for r in rows:",
  "   if r['kind'] in ('readdir','readdirNames'):hit=hit or r['path'] in changed",
  "   else:hit=hit or r['path'] in c['moved']",
  "  if hit:gone.append(o)",
  " out.append(sorted(gone))",
  "print(json.dumps(out))",
 ].join("\n");
 const run=spawnSync("python3",["-I","-c",script],{input:JSON.stringify(table),encoding:"utf8"});
 expect(run.status).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(await Promise.all((table.cases as Case[]).map(testCase=>forgottenNames(testCase,true))));
});

test("the plain rule forgets every root lister for the same non-member churn: the cause of the forgotten read",async()=>{
 const churn={name:"root churn",after:{},moved:["/w/.gitignore","/w/offload-reachable.json","/w","/w/hub/Cargo.lock"],forgotten:[]};
 expect(await forgottenNames(churn,true)).toEqual(["ignore-reader"]);
 const plain=createPathRowMatcherV1(churn.moved);
 expect(Object.entries(table.owners).filter(([,rows])=>rows.some(row=>plain(row))).map(([name])=>name).sort()).toEqual(["ignore-reader","root-lister","root-names-lister"]);
});

test("1413 owners that list the root keep their memo while the root churns by non-member files and by mtime",async()=>{
 const state:State=structuredClone(table.before),scope=createMovedScopeV1({member,list:directory=>entries(state,directory),globalSuffixes:table.globalSuffixes});
 const memo=createTakenMemoV1({holds:()=>true,retain:()=>undefined,scope});
 for(let at=0;at<1413;at++)memo.remember("owner-"+at,{key:"k",project:{at},rows:[{kind:"readdir",path:"/w"},{kind:"file",path:"/w/pkg/Cargo.toml"}]});
 state["/w"]={...state["/w"],"offload-reachable.json":"f"};
 expect(memo.evictReferencing(["/w/.gitignore","/w/offload-reachable.json","/w","/w/hub/Cargo.lock"])).toBe(0);
 expect(memo.size).toBe(1413);
 state["/w"]={...state["/w"],"Cargo.lock":"f","package.json":"f"};
 expect(memo.evictReferencing(["/w/package.json"])).toBe(1413);
});

test("the same moved set twice forgets by the plain rule, so a stale row the finest rule missed leaves the next pass",async()=>{
 const state:State=structuredClone(table.before),scope=createMovedScopeV1({member,list:directory=>entries(state,directory)});
 const memo=createTakenMemoV1({holds:()=>true,retain:()=>undefined,scope});
 memo.remember("a",{key:"k",project:{},rows:[{kind:"readdir",path:"/w"}]});
 expect(memo.evictReferencing(["/w/.gitignore"])).toBe(0);
 expect(memo.evictReferencing(["/w/.gitignore"],{exact:true})).toBe(1);
});

test("on a real directory a non-member file, a rewrite and an mtime change are no change, a member added is",()=>{
 const root=mkdtempSync(join(tmpdir(),"moved-scope-"));
 try{
  mkdirSync(join(root,"pkg"));writeFileSync(join(root,"Cargo.toml"),"a");writeFileSync(join(root,".gitignore"),"x");
  const scope=movedScopeV1();scope.listing.observe(root);
  expect(scope.listing.changed(root)).toBe(false);
  writeFileSync(join(root,".gitignore"),"y");writeFileSync(join(root,"offload-reachable.json"),"{}");writeFileSync(join(root,"Cargo.lock"),"");
  utimesSync(root,new Date(1000),new Date(2000));
  expect(scope.listing.changed(root)).toBe(false);
  writeFileSync(join(root,"package.json"),"{}");
  expect(scope.listing.changed(root)).toBe(true);
  expect(scope.listing.changed(join(root,"nobody-observed"))).toBe(true);
  expect(scope.global("C:\\w\\📚️library\\🔣️taxonomy.json".replaceAll("\\","/"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
