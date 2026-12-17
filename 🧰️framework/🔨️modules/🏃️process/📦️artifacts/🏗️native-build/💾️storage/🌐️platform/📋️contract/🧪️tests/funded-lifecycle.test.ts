import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-lifecycle.json";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("platform.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const node=source.statements.find(statement=>ts.isFunctionDeclaration(statement)&&statement.name?.text==="withNativePlatformFundedChildStorageV1");
 if(!node)throw Error("Funded platform owner missing");
 const js=ts.transpileModule(node.getText(source).replace(/^export /u,"")+";return withNativePlatformFundedChildStorageV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const parent={},input={},fundingInput={},control={},child={},registration={},reservation={},actual={};
 const options={control},funding={},stage=async()=>{},verifyMounted=async()=>{},routes:string[]=[];
 let calls=0;
 const lifecycle=row.lifecycle==="absent"?undefined:{stage:row.lifecycle==="no-stage"?undefined:stage,verifyMounted:row.lifecycle==="no-verifier"?undefined:verifyMounted};
 const withFundedChild=async(p:unknown,o:unknown,f:unknown,body:Function)=>{
  expect([p,o,f]).toEqual([parent,options,funding]);
  routes.push("ordinary");return body(child,reservation,actual);
 };
 const withFundedMountedChild=async(p:unknown,o:unknown,f:unknown,body:Function,s:unknown,v:unknown)=>{
  expect([p,o,f,s,v]).toEqual([parent,options,funding,stage,verifyMounted]);
  routes.push("verified");return body(child,reservation,actual);
 };
 const ports={
  readNativeStorageFundedFactoryV1:(i:unknown,f:unknown)=>{expect([i,f]).toEqual([input,fundingInput]);return {options,funding};},
  checkResourceLeaseControl:(c:unknown)=>expect(c).toBe(control),
  requireNativePlatformImageV1:(p:unknown,c:unknown)=>expect([p,c]).toEqual([parent,control]),
  nativePlatformImageBackendV1:()=>row.supported?"mounted-image":"directory-partition",
  nativeStorageOperationsV1:()=>({withFundedChild,...row.supported?{withFundedMountedChild}:{}}),
  registerNativePlatformImageV1:(c:unknown,option:unknown,backend:string)=>{expect(c).toBe(child);expect(option).toEqual({control:actual});expect(backend).toBe(row.supported?"mounted-image":"directory-partition");return registration;},
 };
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));
 const body=async(c:unknown,r:unknown,phase:unknown)=>{expect([c,r,phase]).toEqual([registration,reservation,actual]);calls++;return "result";};
 const oracle=new Database(":memory:");
 try{
  const result=oracle.query("select case when ?1='absent' then 'ordinary' when ?1='valid' and ?2=1 then 'verified' else 'refused' end route").get(row.lifecycle,Number(row.supported)) as {route:string};
  expect(result.route).toBe(row.route);
  if(row.route==="refused")await expect(Promise.resolve().then(()=>run(parent,input,fundingInput,body,lifecycle))).rejects.toThrow();
  else expect(await run(parent,input,fundingInput,body,lifecycle)).toBe("result");
  expect(routes).toEqual(row.route==="refused"?[]:[row.route]);
  expect(calls).toBe(Number(row.route!=="refused"));
 }finally{oracle.close();}
});
