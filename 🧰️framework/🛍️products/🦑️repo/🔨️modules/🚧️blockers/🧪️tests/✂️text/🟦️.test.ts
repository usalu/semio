/** ✂️ Contract: texts are cut by code point and a lone surrogate never reaches the event log, equal to the shared vectors and the independent Python model; the replay refusal names the origin file.
 * @see ../../✂️text/🧪️vectors.json @see ../../✂️text/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Blockers,Store,StoreError,checksum,cutCodePoints,loneSurrogateEscape,wellFormed,wellFormedJson} from "../../🟦️.ts";
import vectors from "../../✂️text/🧪️vectors.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const python=process.env.SEMIO_PYTHON??"python3";
const model=()=>{const run=spawnSync(python,["-I",here("../../✂️text/🐍️.py"),here("../../✂️text/🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {cuts:string[];wellFormed:boolean[]};};
const temporary=():string=>{const root=mkdtempSync(join(tmpdir(),"blockers-text-"));scratch.push(root);mkdirSync(join(root,".git"));return root;};
const request=(summary:string)=>({agent:"tester",summary,category:"tooling" as const,severity:"blocking" as const,suggestion:{summary:"fix it",kind:"fix" as const,scope:"fleet" as const}});

test("cuts by code point equal the vectors and the Python model, and never leave a lone surrogate",()=>{
 const expected=model();
 vectors.cuts.forEach((row,index)=>{
  const got=cutCodePoints(row.text,row.maximum);
  expect(got,row.name).toBe(row.expected);
  expect(got,row.name).toBe(expected.cuts[index]!);
  expect(got.isWellFormed(),row.name).toBe(true);
 });
 expect("ab😀cd".slice(0,3).isWellFormed()).toBe(false);
});

test("lone surrogate escapes are found as the vectors and the Python model say",()=>{
 const expected=model();
 vectors.wellFormed.forEach((row,index)=>{
  expect(wellFormedJson(row.encoded),row.name).toBe(row.expected);
  expect(wellFormedJson(row.encoded),row.name).toBe(expected.wellFormed[index]!);
 });
 expect(loneSurrogateEscape("{\"a\":\"x\\ud83d\"}")).toBe(7);
 expect(wellFormedJson(`{"a":"${"\ud83d"}"}`)).toBe(false);
 expect(wellFormed("a\ud83db")).toBe("a�b");
});

test("the store refuses a lone surrogate in data, id or kind and leaves the log untouched",()=>{
 const root=temporary(),store=new Store(join(root,"log.jsonl"));
 store.append([{id:"a",kind:"k",data:"{\"t\":\"ok 😀\"}"}]);
 const before=readFileSync(store.path,"utf8");
 for(const input of [{id:"b",kind:"k",data:"{\"t\":\"x\\ud83d\"}"},{id:"c",kind:"k",data:`{"t":"${"\ud83d"}"}`},{id:"d\ud83d",kind:"k",data:"{}"},{id:"e",kind:"k\ude00",data:"{}"}]){
  expect(()=>store.append([input])).toThrow(StoreError);
  try{store.append([input]);}catch(error){expect((error as StoreError).code).toBe("invalid");}
 }
 expect(readFileSync(store.path,"utf8")).toBe(before);
 expect(store.replay()?.length).toBe(1);
});

test("a report whose text carries a lone surrogate is repaired, written well-formed and replays",()=>{
 const root=temporary(),blockers=new Blockers(root,"g1-m08");
 const outcome=blockers.report({...request(`Existing lease database required ${"\ud83d"}`),detail:`broken ${"\ude00"} evidence`,evidence:[`/tmp/${"\ud83d"}`]});
 expect(outcome.blocker.summary).toBe("Existing lease database required �");
 const text=readFileSync(join(blockers.directory,"g1-m08.jsonl"),"utf8");
 expect(text.isWellFormed()).toBe(true);
 expect(loneSurrogateEscape(text)).toBe(-1);
 expect(new Blockers(root,"g1-m08").events().length).toBe(1);
});

test("the replay refusal names the origin file of a corrupt log",()=>{
 const root=temporary(),blockers=new Blockers(root,"g1-m08");
 mkdirSync(blockers.directory,{recursive:true});
 const data="{\"summary\":\"x\\ud83d\"}",body={schema:"semio.event/1",sequence:1,id:"blocker.report:g1-m08-1",kind:"blocker.report",data};
 writeFileSync(join(blockers.directory,"g1-m08.jsonl"),`{"schema":"semio.event/1","sequence":1,"id":"${body.id}","kind":"${body.kind}","data":${data},"checksum":"00"}\n`);
 expect(checksum(body)).not.toBe("00");
 expect(()=>blockers.events()).toThrow(/corrupt event log: g1-m08 at sequence 1/u);
});
