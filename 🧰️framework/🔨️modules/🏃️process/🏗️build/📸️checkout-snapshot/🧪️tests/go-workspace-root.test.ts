import {test,expect} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import {withCheckoutSnapshotV1} from "../🟦️.ts";
import fixture from "./go-workspace-root.json";

const schema={type:"object",additionalProperties:false,required:["version","directory","files","workspace","sum","cases"],properties:{
 version:{const:1},directory:{type:"string"},files:{type:"object",additionalProperties:{type:"string"}},
 workspace:{type:"string"},sum:{type:"string"},cases:{type:"array",minItems:5,items:{
  type:"object",additionalProperties:false,required:["id","work","sum","expectedWork","expectedSum"],properties:{
   id:{type:"string"},work:{type:"boolean"},sum:{type:"boolean"},entries:{type:"array",uniqueItems:true,items:{type:"string"}},
   expectedWork:{type:"boolean"},expectedSum:{type:"boolean"}
  }
 }}
}};

test("default held checkout keeps Go workspace inputs while exact explicit scope remains exact",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"go-workspace-")));
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(base,"land")};
 const observation={now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{}};
 try{
  for(const vector of fixture.cases){
   const workspace=join(base,vector.id),module=join(workspace,fixture.directory);
   mkdirSync(module,{recursive:true});
   for(const [name,body] of Object.entries(fixture.files))writeFileSync(join(module,name),body);
   if(vector.work)writeFileSync(join(workspace,"go.work"),fixture.workspace);
   if(vector.sum)writeFileSync(join(workspace,"go.work.sum"),fixture.sum);
   await withCheckoutSnapshotV1({workspace,entries:vector.entries,environment,observation,retention:{retained:20,minimumFreeBytes:0}},async held=>{
    const work=join(held.root,"go.work"),sum=join(held.root,"go.work.sum");
    expect(existsSync(work),vector.id).toBe(vector.expectedWork);
    expect(existsSync(sum),vector.id).toBe(vector.expectedSum);
    if(vector.expectedWork)expect(readFileSync(work,"utf8")).toBe(fixture.workspace);
    if(vector.expectedSum)expect(readFileSync(sum,"utf8")).toBe(fixture.sum);
    const child=Bun.spawn(["repo","tools","exec","--light","go","--","-C",join(held.root,fixture.directory),"env","GOWORK"],
     {env:{...process.env,GOWORK:"auto",GOENV:"off",GOFLAGS:""},stdout:"pipe",stderr:"pipe"});
    const [stdout,stderr,status]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
    expect(status,stderr).toBe(0);
    const observed=stdout.trim();
    expect(observed.length>0&&resolve(observed)===work,vector.id).toBe(vector.expectedWork);
   });
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);
