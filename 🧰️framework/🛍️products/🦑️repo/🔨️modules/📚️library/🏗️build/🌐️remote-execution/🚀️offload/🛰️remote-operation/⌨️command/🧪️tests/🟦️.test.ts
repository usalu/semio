import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetRunCliV1,type RemoteRunCommandPortsV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../../🧪️tests/native-source-vectors.json" with {type:"json"};

test("fleet run forwards a closed native-source request only with wire output and a matching test",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-native-source-issuer-"));
 const requests:Record<string,unknown>[]=[],lines:string[]=[];
 const own:RemoteRunCommandPortsV1={scratch:root,registry:join(root,"registry"),progress:()=>{},ports:{
  replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
  candidates:async()=>[{origin:"g1-m04"}],
  openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
  ship:async({spec})=>{
   const path=spec.files.values().next().value;
   if(!path)throw Error("Missing staged request");
   requests.push(JSON.parse(readFileSync(path,"utf8")));
   return {declined:"unavailable",detail:"fixture"} as const;
  }
 }};
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/NativeSourceRequest"});
 const args=["run","--on=g1-m04","--platform=linux-x64","test-file","--json","a.rs"];
 const env={SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"};
 const write=(line:string)=>lines.push(line);
 try{
  for(const vector of vectors.cases){
   expect(validate(vector.value),vector.name).toBe(vector.valid);
   const count=requests.length;
   expect(await runFleetRunCliV1(root,args,{...env,SEMIO_FLEET_NATIVE_SOURCE:JSON.stringify(vector.value)},write,own)).toBe(2);
   expect(requests,vector.name).toHaveLength(count+Number(vector.valid));
   expect(JSON.parse(lines.pop()!).fault.code).toBe(vector.valid?"unavailable":"refused-argument");
   if(vector.valid)expect(requests.at(-1)?.nativeSource).toEqual(vector.value);
  }
  const value=JSON.stringify(vectors.cases[0]!.value);
  expect(await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en",SEMIO_FLEET_NATIVE_SOURCE:value},write,own)).toBe(2);
  expect(lines.pop()).toContain("SEMIO_FLEET_NATIVE_SOURCE");
  expect(await runFleetRunCliV1(root,args,{...env,SEMIO_FLEET_NATIVE_SOURCE:"{"},write,own)).toBe(2);
  expect(JSON.parse(lines.pop()!).fault.code).toBe("refused-argument");
  const wrongPlatform=args.map(arg=>arg==="--platform=linux-x64"?"--platform=win32-x64":arg);
  expect(await runFleetRunCliV1(root,wrongPlatform,{...env,SEMIO_FLEET_NATIVE_SOURCE:value},write,own)).toBe(2);
  expect(JSON.parse(lines.pop()!).fault.code).toBe("refused-argument");
  expect(requests).toHaveLength(1);
  expect(await runFleetRunCliV1(root,args,env,write,own)).toBe(2);
  expect(requests).toHaveLength(2);
  expect(requests[1]).not.toHaveProperty("nativeSource");
 }finally{rmSync(root,{recursive:true,force:true});}
});
