import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./retirement-route.json";

test.each(cases)("$case",async row=>{
 const source=ts.createSourceFile("platform.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withNativePlatformFundedRetirementChildV1");if(!node)throw Error("Retirement owner missing");
 const js=ts.transpileModule(node.getText(source)+";return withNativePlatformFundedRetirementChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,parent={},cleanup={},request={},enrollment={},control={},child={},children=new Map(),events:string[]=[];
 const operation=row.owner?async(p:unknown,_options:unknown,c:unknown,r:unknown,e:unknown,run:Function)=>{expect([p,c,r,e]).toEqual([parent,cleanup,request,enrollment]);events.push("exclusive");return run(child,control);}:undefined;
 const ports={nativePlatformImageBackendV1:()=>row.parent,nativeExistingStorageBackendV1:()=>({id:row.child}),nativeStorageOperationsV1:()=>({withRecoveredMountedRetirement:operation}),withNativePlatformChildStorageV1:async(_p:unknown,_o:unknown,body:Function)=>{events.push("ordinary");return body(child);},registerNativePlatformImageV1:(image:unknown,options:{control:unknown},backend:unknown)=>{expect([options.control,backend]).toEqual([control,"mounted-image"]);return image;},platformChildren:children};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1=?2 then 'ordinary' when ?1='directory-partition' and ?2='mounted-image' and ?3=1 then 'exclusive' else 'refused' end route").get(row.parent,row.child,+row.owner) as {route:string};expect(oracle.route).toBe(row.route);
 const work=()=>run(parent,{directory:"/child"},cleanup,request,enrollment,async(image:unknown)=>{if(row.route==="exclusive")expect(children.get(image)).toBe(parent);return "ok";});
 if(row.route==="refused")expect(work).toThrow();else expect(await work()).toBe("ok");expect(events).toEqual(row.route==="refused"?[]:[row.route]);expect(children.size).toBe(0);
});
