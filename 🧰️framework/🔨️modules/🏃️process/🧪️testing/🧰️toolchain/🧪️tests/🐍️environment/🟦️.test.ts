/** 🐍️ Contract: every oracle gets its Python from the one helper, which answers only the interpreter of the locked environment (the runner's binding, `SEMIO_PYTHON`, the one the repository provisions), probed for the exact packages the lock pins, and refuses in both languages when a machine does not have it; the pins equal `uv.lock` read by an independent Python oracle.
 * @see ../../🐍️environment/🟦️.ts, ./🐍️.py */
import{spawnSync}from"node:child_process";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{describeTestPythonV1,resolveTestPythonV1,TEST_PYTHON_PACKAGES_V1}from"../../🐍️environment/🟦️.ts";
import{requireTestToolV1,testPythonV1}from"../../🟦️.ts";
import protocol from"../../🐍️environment/🔣️.json"with{type:"json"};
import vectors from"./🔣️.json"with{type:"json"};

const root=fileURLToPath(new URL("../../../../../../../",import.meta.url)),lock=join(root,"uv.lock");
const oracle=()=>{const done=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url)),fileURLToPath(new URL("../../🐍️environment/🔣️.json",import.meta.url)),lock],{encoding:"utf8"});expect(done.status,done.stderr).toBe(0);return JSON.parse(done.stdout) as {verdicts:{path:string|null;tried:string[];reason:string|null}[];locked:Record<string,string>};};
const printed=(stdout:{python:string;set:Record<string,string>}|null):string=>stdout===null?"":`python ${stdout.python}\n`+Object.entries({...TEST_PYTHON_PACKAGES_V1,...stdout.set}).map(([name,version])=>`${name} ${version}\n`).join("");
const answer=(row:(typeof vectors)[number])=>resolveTestPythonV1("/checkout",row.environment,{exists:path=>row.exists.includes(path),run:command=>{const run=(row.runs as Record<string,{status:number;stdout:{python:string;set:Record<string,string>}|null}>)[command];return run===undefined?{status:1,stdout:""}:{status:run.status,stdout:printed(run.stdout)};}},()=>row.provisioned);

test("every vector gives its interpreter or its reason in both languages, and no PATH is ever asked",()=>{
 for(const row of vectors){
  const outcome=answer(row);
  expect(outcome.path,row.name).toBe(row.path);expect(outcome.tried,row.name).toEqual(row.tried);
  if(row.path===null){
   expect(outcome.problem?.en,row.name).toContain((row as {en:string}).en);expect(outcome.problem?.de,row.name).toContain((row as {de:string}).de);
   expect(describeTestPythonV1(outcome,{SEMIO_LANGUAGE:"en"})).toContain("repo dependencies sync --all");
   expect(describeTestPythonV1(outcome,{SEMIO_LANGUAGE:"de"})).toContain("Python-Testumgebung ist nicht nutzbar");
  }
 }
});

test("the verdicts equal the independent Python oracle",()=>{
 const found=oracle().verdicts;expect(found.length).toBe(vectors.length);
 for(const [at,row] of vectors.entries()){const outcome=answer(row);expect({path:outcome.path,tried:outcome.tried},row.name).toEqual({path:found[at]!.path,tried:found[at]!.tried});expect(outcome.problem===null,row.name).toBe(found[at]!.reason===null);}
});

test("the pinned packages are the versions uv.lock locks, read by a regular expression in the oracle",()=>{
 expect(oracle().locked).toEqual(TEST_PYTHON_PACKAGES_V1);
 expect(Object.keys(protocol.packages).length).toBeGreaterThan(0);
});

test("on this machine the helper answers the real environment of the lock or refuses with its reason, and the answer imports every pinned package at its pinned version",()=>{
 const outcome=resolveTestPythonV1(root);
 if(outcome.path===null){expect(()=>requireTestToolV1("python")).toThrow("repo dependencies sync --all");expect(testPythonV1()).toBeNull();return;}
 expect(testPythonV1()).toBe(outcome.path);expect(requireTestToolV1("python")).toBe(outcome.path);
 for(const [name,pin] of Object.entries(TEST_PYTHON_PACKAGES_V1)){
  const done=spawnSync(outcome.path,["-I","-c",`from importlib.metadata import version;import ${name};print(version("${name}"))`],{encoding:"utf8"});
  expect(done.status,done.stderr).toBe(0);expect(done.stdout.trim()).toBe(pin);
 }
});

test("the lock file is where the protocol says",()=>{expect(readFileSync(join(root,protocol.lock),"utf8")).toContain('name = "jsonschema"');});
