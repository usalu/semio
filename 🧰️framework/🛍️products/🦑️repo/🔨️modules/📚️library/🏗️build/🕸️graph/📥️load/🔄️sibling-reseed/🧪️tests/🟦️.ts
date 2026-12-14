/** 🔄️ Contract: a read that is still discovering picks up the memos and partial segments other reads publish meanwhile, never reads a consumed file again, consumes a large memo in slices, and seeds exactly the owners an independent CPython model finds in the files.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {createPartialSegmentWriterV1} from "../../🧠️admission-memo/🧩️segments/🟦️.ts";
import {packAdmissionMemoV1,writeAdmissionMemoV1} from "../../🧠️admission-memo/🟦️.ts";
import {createSiblingReseedV1} from "../🟦️.ts";

const format="f".repeat(64),sid=(letter:string)=>letter.repeat(64),own=sid("9");
const base=mkdtempSync(join(tmpdir(),"sibling-reseed-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const row=(path:string)=>({kind:"file",path,fact:{version:1}});
const entry=(name:string,from:string)=>({suffix:name+"\0[[],[]]",facts:{from,name},rows:[row("/w/"+name+"/project.json")]});
const directory=()=>{const dir=mkdtempSync(join(base,"d-"));mkdirSync(dir,{recursive:true});return dir;};
const memo=async(dir:string,scope:string,owners:string[],at:number,memoFormat=format)=>{
 const entries=owners.map(name=>entry(name,scope[0]!));
 const value=packAdmissionMemoV1({format:memoFormat,scope,admission:{owners,files:[],targets:{},inputs:{},catalogProviders:[]} as never,observations:entries.flatMap(each=>each.rows),owners:entries});
 const file=join(dir,scope+".admission.json");expect(await writeAdmissionMemoV1(file,value,1<<24)).toBe(true);utimesSync(file,at/1000,at/1000);
};
const setup=(dir:string,extra:{maximumOwnersPerLook?:number;maximumFilesPerLook?:number;intervalMilliseconds?:number;now?:()=>number}={})=>{
 const seeded=new Map<string,string>();
 const reseed=createSiblingReseedV1({directory:dir,scope:own,format,known:()=>[...seeded.keys()].map(name=>name+"\0[[],[]]"),seed:(suffix,facts)=>{seeded.set(suffix.split("\0")[0]!,(facts as {from:string}).from);},...extra});
 return{seeded,reseed};
};
const model=(dir:string)=>JSON.parse(spawnSync("python3",["-I","-c",`
import json,os,re,sys
d=json.load(sys.stdin);out={}
pat=re.compile(r"^([0-9a-f]{64})\\.(admission|partial\\.\\d{6})\\.json$")
files=[]
for n in os.listdir(d["dir"]):
    m=pat.match(n)
    if not m or m.group(1)==d["own"]: continue
    p=os.path.join(d["dir"],n)
    try: v=json.load(open(p))
    except Exception: continue
    if v.get("format")!=d["format"]: continue
    files.append((m.group(2)!="admission",os.stat(p).st_mtime,n,v))
files.sort(key=lambda t:(not t[0],-t[1],t[2]))
for _,_,n,v in files:
    for o in v["owners"]:
        s=o["suffix"].split("\\0")[0]
        if s not in out: out[s]=n[0]
print(json.dumps(out,sort_keys=True))
`],{input:JSON.stringify({dir,own,format}),encoding:"utf8"}).stdout) as Record<string,string>;
const sorted=(map:Map<string,string>)=>Object.fromEntries([...map].sort(([a],[b])=>a<b?-1:1));

test("a memo published after the first look is picked up by the next look, and nothing is read twice",async()=>{
 const dir=directory(),{seeded,reseed}=setup(dir);
 await memo(dir,sid("1"),["a","b"],1_000_000);
 expect(await reseed.look(true)).toMatchObject({files:1,owners:2,pending:0});
 expect(await reseed.look(true)).toMatchObject({files:0,owners:0,pending:0});
 await memo(dir,sid("2"),["b","c"],2_000_000);
 await createPartialSegmentWriterV1({directory:dir,scope:sid("3"),format,maximumBytes:1<<20}).append([entry("d","3")]);
 expect(await reseed.look(true)).toMatchObject({files:2,owners:2,pending:0});
 expect(await reseed.look(true)).toMatchObject({files:0,owners:0});
 expect(sorted(seeded)).toEqual({a:"1",b:"1",c:"2",d:"3"});
 await reseed.close();
});

test("a large memo is consumed in slices through one cursor and the slices add up to the independent model",async()=>{
 const dir=directory(),{seeded,reseed}=setup(dir,{maximumOwnersPerLook:2});
 await memo(dir,sid("1"),["a","b","c","d","e"],1_000_000);
 const looks=[];for(let count=0;count<5;count++)looks.push(await reseed.look(true));
 expect(looks.map(each=>each.owners)).toEqual([2,2,1,0,0]);
 expect(sorted(seeded)).toEqual(model(dir));
 await reseed.close();
});

test("own scope, foreign formats, damaged files and owners already known are never seeded; the seeded set equals the model",async()=>{
 const dir=directory(),{seeded,reseed}=setup(dir);
 await memo(dir,sid("1"),["a","b"],1_000_000);await memo(dir,sid("2"),["x"],2_000_000,"e".repeat(64));await memo(dir,own,["own"],3_000_000);
 require("node:fs").writeFileSync(join(dir,sid("5")+".admission.json"),"{not json");
 seeded.set("a","known");
 await reseed.look(true);
 expect(seeded.get("a")).toBe("known");expect(seeded.has("x")).toBe(false);expect(seeded.has("own")).toBe(false);
 const expected=model(dir);delete expected.a;expect(Object.fromEntries([...seeded].filter(([name])=>name!=="a"))).toEqual(expected);
 await reseed.close();
});

test("a look inside the interval is skipped without listing, and an aborted read stops",async()=>{
 const dir=directory();let clock=1000;
 const{seeded,reseed}=setup(dir,{intervalMilliseconds:100,now:()=>clock});
 await memo(dir,sid("1"),["a"],1_000_000);
 await reseed.maybe();expect(seeded.size).toBe(0);
 clock+=100;await reseed.maybe();expect(seeded.size).toBe(1);
 await memo(dir,sid("2"),["b"],2_000_000);
 clock+=50;await reseed.maybe();expect(seeded.has("b")).toBe(false);
 clock+=60;await reseed.maybe();expect(seeded.has("b")).toBe(true);
 const controller=new AbortController(),aborted=createSiblingReseedV1({directory:dir,scope:own,format,known:()=>[],seed:()=>{},signal:controller.signal});
 controller.abort();await expect(aborted.look(true)).rejects.toThrow();
 await reseed.close();
});
