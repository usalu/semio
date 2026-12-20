import {spawnSync} from "node:child_process";
import {resolve} from "node:path";
import {expect,test} from "bun:test";
import {decodeNativeTypecheckCompilerResultV1} from "../🟦️.ts";
import fixture from "./result.json" with {type:"json"};

const receipt={version:1,status:0,signal:null,timedOut:false,overflow:false,fileListCharacters:0};
const wire=(body:string,header:Readonly<Record<string,unknown>>={})=>JSON.stringify({...receipt,...header})+"\n"+body;

test("the compiler receipt returns the exact native file prefix and diagnostics",()=>{
 const root=resolve("native-typecheck-fixture"),data=JSON.parse(JSON.stringify(fixture).replaceAll("{root}",root.split("\\").join("/")));
 const completed=spawnSync("python3",["-I","-c",String.raw`import json,sys
data=json.load(sys.stdin)
known=set(data['existing'])
for row in data['cases']:
    files=[]
    diagnostics=[]
    for line in row['body'].replace('\r\n','\n').split('\n'):
        (files if line in known else diagnostics).append(line)
    prefix='\n'.join(files)
    print(json.dumps({'files':files,'diagnostics':'\n'.join(diagnostics),'characters':len(prefix.encode('utf-16-le'))//2}))`],{input:JSON.stringify(data),encoding:"utf8"});
 expect(completed.status,completed.stderr).toBe(0);
 const oracle=completed.stdout.trim().split("\n").map(line=>JSON.parse(line));
 for(const [index,row] of data.cases.entries()){
  const expected=oracle[index];
  expect(row.files).toEqual(expected.files);
  expect(row.diagnostics).toBe(expected.diagnostics);
  const decoded=decodeNativeTypecheckCompilerResultV1(wire(row.files.join("\n")+row.diagnostics,{fileListCharacters:expected.characters}));
  expect(decoded.files,row.name).toEqual(row.files);
  expect(decoded.output,row.name).toBe(row.diagnostics);
 }
});

test("incomplete or interrupted compiler receipts cannot carry file evidence",()=>{
 for(const malformed of[
  wire("short",{fileListCharacters:99}),
  wire("relative.ts",{fileListCharacters:11}),
  wire(resolve("fixture.ts"),{fileListCharacters:resolve("fixture.ts").length,timedOut:true}),
  wire(resolve("fixture.ts"),{fileListCharacters:resolve("fixture.ts").length,status:null,signal:15}),
  wire("",{overflow:true}),
 ])expect(()=>decodeNativeTypecheckCompilerResultV1(malformed)).toThrow();
 expect(decodeNativeTypecheckCompilerResultV1(wire("raw\r\n",{status:null,timedOut:true}))).toMatchObject({files:[],output:"raw\r\n"});
 expect(decodeNativeTypecheckCompilerResultV1(wire("raw\r\n",{status:null,signal:15}))).toMatchObject({files:[],output:"raw\r\n"});
});
