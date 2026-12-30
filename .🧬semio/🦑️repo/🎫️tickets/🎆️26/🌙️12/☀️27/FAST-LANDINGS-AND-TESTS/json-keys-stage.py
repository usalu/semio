"""🔑️ Builds `json-keys-stage`: a landing refuses a JSON file that names a key twice in one object, a merge never makes one, and the three files that hold one lose the second line. Sits on `stage-test-on-workers-stage` where both change a file. Usage: python3 -I json-keys-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';G=H+'stage-test-on-workers-stage/tree/';S=H+'json-keys-stage/'
P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';L=P+'🏗️build/🚉️land/'
shutil.rmtree('/Users/ueli/.local/share/semio/json-keys-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def start(p):
    b=open(G+p if os.path.exists(G+p) else R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);return b.decode()
def edit(p,*pairs):
    t=start(p)
    for a,c in pairs:assert t.count(a)==1,(p,t.count(a),a[:80]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
def once(p,key):
    rows=start(p).split('\n');stack=[set()];out=[];dropped=0
    for r in rows:
        w=r.strip()
        if w.startswith('"'+key+'":'):
            if r in stack[-1]:dropped+=1;continue
            stack[-1].add(r)
        for c in __import__('re').sub(r'"(?:[^"\\]|\\.)*"','',r):
            if c=='{':stack.append(set())
            elif c=='}':stack.pop()
        out.append(r)
    t='\n'.join(out)
    def unique(x):assert len({k for k,_ in x})==len(x),p;return dict(x)
    assert json.loads(t,object_pairs_hook=unique)==json.loads('\n'.join(rows));print(p[-60:],'lines dropped',dropped);assert dropped;put(p,t)
once(L+'🔣️.json','merge')
once(P+'🏃️process/🦀️cargo/🛤️native/🎚️test-policy/🧬️schema/testPolicy.json','zeroTests')
once(P+'🏗️build/🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/🔣️.json','api')
new(L+'🔑️repeated-keys/🟦️.ts','''/** 🔑️ A key that one object of a JSON text names more than once: every parser keeps the last one silently, so the others are lost without a word.
 * @see https://www.rfc-editor.org/rfc/rfc8259#section-4 */
export type LandRepeatedKeyV1=Readonly<{key:string;first:number;line:number}>;

/** 🔎️ Every repeated key with the line of its first and of the repeating mention; none when the text does not parse, which other checks name. */
export function landRepeatedKeysV1(text:string):readonly LandRepeatedKeyV1[]{
 try{JSON.parse(text);}catch{return [];}
 const open:(Map<string,number>|null)[]=[],found:LandRepeatedKeyV1[]=[],tokens=[...text.matchAll(/"(?:[^"\\\\]|\\\\.)*"|[{}[\\]:\\n]/gu)].map(match=>match[0]),next=(at:number):string|undefined=>{let after=at+1;while(tokens[after]==="\\n")after++;return tokens[after];};
 let line=1;
 for(const [at,token] of tokens.entries()){
  if(token==="\\n")line++;
  else if(token==="{")open.push(new Map());
  else if(token==="[")open.push(null);
  else if(token==="}"||token==="]")open.pop();
  else if(token.startsWith('"')&&next(at)===":"){const seen=open.at(-1)!,key=JSON.parse(token) as string,first=seen.get(key);if(first===undefined)seen.set(key,line);else found.push({key,first,line});}
 }
 return found;
}
''')
edit(L+'🟦️.ts',
 ('import {landLiveBytesV1,landLiveTextV1} from "./📖️live-read/🟦️.ts";\n','import {landLiveBytesV1,landLiveTextV1} from "./📖️live-read/🟦️.ts";\nimport {landRepeatedKeysV1} from "./🔑️repeated-keys/🟦️.ts";\n'),
 (''' const open:(Set<string>|null)[]=[],tokens=text.match(/"(?:[^"\\\\]|\\\\.)*"|[{}[\\]:]/gu)??[];
 for(const [at,token] of tokens.entries()){
  if(token==="{")open.push(new Set());
  else if(token==="[")open.push(null);
  else if(token==="}"||token==="]")open.pop();
  else if(token.startsWith('"')&&tokens[at+1]===":"){const seen=open.at(-1)!,key=JSON.parse(token) as string;if(seen.has(key))return undefined;seen.add(key);}
 }
''',' if(landRepeatedKeysV1(text).length)return undefined;\n'),
 ('const parsesAsNamed=(path:string,bytes:Uint8Array):boolean=>{\n if(!path.endsWith(".json"))return true;\n try{JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));return true;}catch{return false;}\n};',
  '/** 🧾️ Whether a file named `.json` holds JSON in which no object names a key twice. */\nconst parsesAsNamed=(path:string,bytes:Uint8Array):boolean=>{\n if(!path.endsWith(".json"))return true;\n try{const text=new TextDecoder("utf-8",{fatal:true}).decode(bytes);JSON.parse(text);return landRepeatedKeysV1(text).length===0;}catch{return false;}\n};'),
 ('   content=result.beside;beside.push(entry.path);\n  }\n','   content=result.beside;beside.push(entry.path);\n  }else if(!parsesAsNamed(entry.path,content)&&parsesAsNamed(entry.path,bytes.get(entry.path)!)&&parsesAsNamed(entry.path,theirs)){\n   remaining.push({...problem,texts:{stage:holds(join(directory,"tree",entry.path),bytes.get(entry.path)!),live:holds(resolve(root,entry.path),theirs),base:holds(join(directory,"base",entry.base??landHashV1(original)),original)}});continue;\n  }\n'))
edit(L+'🔬️gates/🟦️.ts',
 ('import {landJsonReachV1,landMissingJsonFilesV1} from "../🧾️json-reach/🟦️.ts";\n','import {landJsonReachV1,landMissingJsonFilesV1} from "../🧾️json-reach/🟦️.ts";\nimport {landRepeatedKeysV1} from "../🔑️repeated-keys/🟦️.ts";\n'),
 (' await timed("dangling-imports",reached.length?undefined:"skip.scripts",async()=>{\n',' const jsonWritten=input.changeset.entries.filter(entry=>entry.op==="write"&&entry.path.endsWith(".json")).map(entry=>entry.path);\n await timed("dangling-imports",reached.length||jsonWritten.length?undefined:"skip.scripts",async()=>{\n  const repeated=jsonWritten.flatMap(file=>landRepeatedKeysV1(new TextDecoder().decode(input.changeset.bytes.get(file)!)).map(row=>({file,line:text("json.repeated-key",{file,...row})})));\n'),
 ('  return {passed:!caused.length,liveRed:excused.length>0,lines:caused.map(row=>row.line),kept:excused,blame:caused.map(row=>row.file)};\n });\n if(tooled)','  return {passed:!caused.length&&!repeated.length,liveRed:excused.length>0,lines:[...caused,...repeated].map(row=>row.line),kept:excused,blame:[...caused,...repeated].map(row=>row.file)};\n });\n if(tooled)'))
edit(L+'📖️texts/🔣️.json',('    "dangling.json-file": {\n','    "json.repeated-key": {\n      "en": "{file} names the key {key} twice in one object, on lines {first} and {line}; only the last one would count",\n      "de": "{file} nennt den Schlüssel {key} zweimal in einem Objekt, in den Zeilen {first} und {line}; nur der letzte würde gelten"\n    },\n    "dangling.json-file": {\n'))
T=L+'🧪️tests/🔑️repeated-keys/'
new(T+'🔣️.json',json.dumps({"cases":[
 {"name":"no key twice","text":'{"a": 1, "b": {"a": 2}}',"repeated":[]},
 {"name":"the same line twice, as a merge leaves it","text":'{\n "merge": {"x": 1},\n "merge": {"x": 1}\n}',"repeated":[["merge",2,3]]},
 {"name":"in an inner object of an array","text":'[{"a": 1}, {"a": 1,\n"a": 2}]',"repeated":[["a",1,2]]},
 {"name":"three times","text":'{"a": 1,\n"a": 2,\n"a": 3}',"repeated":[["a",1,2],["a",1,3]]},
 {"name":"the same key in neighbouring objects","text":'[{"a": 1}, {"a": 2}]',"repeated":[]},
 {"name":"an escaped spelling of the same key","text":'{"a": 1,\n"\\u0061": 2}',"repeated":[["a",1,2]]},
 {"name":"braces, colons and quotes inside texts","text":'{"a": "{\\"a\\": 1, \\"a\\": 2}",\n"b": ["a", "a"]}',"repeated":[]},
 {"name":"the colon on the next line","text":'{"a"\n: 1, "a": 2}',"repeated":[["a",1,2]]},
 {"name":"a text that is no JSON is named elsewhere","text":'{"a": 1, "a": 2,}',"repeated":[]}]},ensure_ascii=False,indent=1)+'\n')
new(T+'🐍️.py','''#!/usr/bin/env python3
"""🐍️ Independent oracle of the repeated keys: the standard JSON reader of Python hands over every pair of an object, repeated ones too."""
import json
import os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    CASES = json.load(handle)["cases"]


def repeated(text):
    found = []

    def pairs(rows):
        seen = set()
        for key, _ in rows:
            if key in seen:
                found.append(key)
            seen.add(key)
        return dict(rows)

    try:
        json.loads(text, object_pairs_hook=pairs)
    except ValueError:
        return []
    return found


print(json.dumps([sorted(repeated(row["text"])) for row in CASES]))
''')
new(T+'🟦️.ts','''/** 🔑️ Law: a landing refuses a JSON file it writes in which one object names a key twice, a merge of two sides that each hold the key once never makes one, and no JSON file of the landing itself does.
 * @see ../../🔑️repeated-keys/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landBaseProblemsV1,landChangesetV1,landHashV1,landRebaseV1,readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1} from "../../🔬️gates/🟦️.ts";
import {landRepeatedKeysV1} from "../../🔑️repeated-keys/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const encode=(text:string):Uint8Array=>new TextEncoder().encode(text),policy=readLandPolicyV1(),limits={...policy,overlay:{...policy.overlay,roots:["lib"]},gates:{...policy.gates,affected:false}};
const write=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const scratch=async(run:(directory:string)=>void|Promise<void>):Promise<void>=>{const directory=mkdtempSync(join(tmpdir(),"semio-repeated-keys-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

for(const row of fixture.cases)test(row.name,()=>{expect(landRepeatedKeysV1(row.text).map(found=>[found.key,found.first,found.line])).toEqual(row.repeated as [string,number,number][]);});

test("the independent oracle names the same keys",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.repeated.map(found=>found[0]).sort()));
});

test("the landing refuses a written file with a repeated key in both languages and names both lines",()=>scratch(async directory=>{
 const landing=async(text:string,language:"en"|"de")=>{
  const written={"lib/a.json":text};
  for(const tree of ["live","overlay"])write(join(directory,tree,"lib/a.json"),tree==="live"?"{}":text);
  const changeset:LandChangesetV1={stage:{version:1,id:"s",lane:"T1",title:"t",bases:{},deletes:[]},entries:Object.keys(written).map(path=>({path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"})),bytes:new Map(Object.entries(written).map(([path,content])=>[path,encode(content)]))};
  const rows=await landRunGatesV1({root:join(directory,"live"),overlay:join(directory,"overlay"),cacheDirectory:join(directory,"cache"),changeset,language,bench:false},{typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0},limits);
  return rows.find(row=>row.id==="dangling-imports")!;
 };
 for(const [language,word] of [["en","twice"],["de","zweimal"]] as const){
  const red=await landing("{\\n \\"k\\": 1,\\n \\"k\\": 1\\n}",language);
  expect(red.status).toBe("failed");expect(red.detail.join()).toContain(word);expect(red.detail.join()).toMatch(/lib\\/a\\.json.* 2 .* 3/u);
  expect((await landing("{\\n \\"k\\": 1\\n}",language)).status).toBe("passed");
 }
}));

test("two sides that add the same key at different places are a conflict, not a file with the key twice",()=>scratch(directory=>{
 const rows=Array.from({length:12},(_,at)=>` "k${at}": ${at}`),text=(lines:readonly string[])=>"{\\n"+lines.join(",\\n")+"\\n}\\n",base=text(rows),ours=text([rows[0]!," \\"added\\": 1",...rows.slice(1)]),theirs=text([...rows.slice(0,10)," \\"added\\": 1",...rows.slice(10)]);
 const judge=(live:string)=>{
  const root=join(directory,"live"),stage=join(directory,"stage"),sha=landHashV1(encode(base));
  write(join(root,"lib/a.json"),live);write(join(stage,"tree/lib/a.json"),ours);write(join(stage,"base",sha),base);
  write(join(stage,"stage.json"),JSON.stringify({version:1,id:"s1",lane:"T1",title:"t",bases:{"lib/a.json":sha},deletes:[]}));
  const changeset=landChangesetV1(stage,limits);
  return landRebaseV1(root,stage,changeset,landBaseProblemsV1(root,changeset),undefined,undefined,{keep:join(directory,"kept")});
 };
 const twice=judge(theirs);
 expect([twice.merged,twice.remaining.map(row=>row.path)]).toEqual([[],["lib/a.json"]]);
 const fine=judge(theirs.replace("added","other"));
 expect([fine.merged,fine.remaining]).toEqual([["lib/a.json"],[]]);
}));

test("no JSON file of the landing names a key twice",()=>{
 const root=join(import.meta.dir,"../.."),files=readdirSync(root,{recursive:true,encoding:"utf8"}).filter(path=>path.endsWith(".json"));
 expect(files.length).toBeGreaterThan(20);
 expect(files.flatMap(path=>landRepeatedKeysV1(readFileSync(join(root,path),"utf8")).map(row=>path+" "+row.key))).toEqual([]);
});
''')
json.dump({"version":1,"id":"json-keys-stage","lane":"agent","title":"A landing refuses a JSON file that names a key twice, and a merge never makes one","after":["stage-test-on-workers-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
