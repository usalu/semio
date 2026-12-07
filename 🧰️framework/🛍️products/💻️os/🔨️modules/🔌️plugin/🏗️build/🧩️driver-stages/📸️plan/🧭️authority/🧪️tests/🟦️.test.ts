import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {requireComponentSourceV1,requireComponentSourcePlanV1,requireComponentSourceDeclarationV1,requireRetainedComponentBuildV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("component source authorities are exclusive and reject forged proofs",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const oracle=db.query("select case when ?1=1 and ?2=1 then 'exclusive' when ?1=1 or ?2=1 then 'forged' else 'live' end verdict").get(Number(row.prepared),Number(row.retained)) as {verdict:string};
  expect(oracle.verdict,row.id).toBe(row.expected);
  const input={...row.prepared?{preparedCut:{}}:{},...row.retained?{retainedClaim:{}}:{}};
  const authority=input as never,invocation={} as never,control={} as never;
  const routes=[()=>requireComponentSourceV1(authority,invocation,control),()=>requireComponentSourcePlanV1(authority,invocation,control,new Set(["fixture"])),()=>requireComponentSourceDeclarationV1(authority,invocation,control,"Cargo.toml","fixture")];
  for(const route of routes){
   if(row.expected==="live")expect(route()).toBeUndefined();
   else expect(route).toThrow(row.expected==="exclusive"?"One component source authority required":"");
  }
 }}finally{db.close();}
});

test("retained builds require release model and the paired private emitter",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.build){const oracle=db.query("select (not ?1 and not ?2) or (?1 and ?2 and ?3='release' and ?4='model' and not ?5 and not ?6) accepted").get(Number(row.retained),Number(row.emitter),row.mode,row.facet,Number(row.emitterHeld),Number(row.emitterPin)) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);if(row.accepted)expect(()=>requireRetainedComponentBuildV1(row)).not.toThrow();else expect(()=>requireRetainedComponentBuildV1(row)).toThrow();}}finally{db.close();}
});

test("specialized component projections perform one custody check",()=>{
 const file=ts.createSourceFile("authority.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const code=ts.transpileModule(file.statements.filter(ts.isFunctionDeclaration).map(node=>node.getText(file).replace(/^export /u,"")).join("\n")+"\nreturn [requireComponentSourcePlanV1,requireComponentSourceDeclarationV1]",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   let checks=0;
   const check=()=>{checks++;};
   const [plan,declaration]=new Function("requirePreparedComponentCutV1","requireRetainedComponentClaimV1","requirePreparedComponentCutPlanV1","requireRetainedComponentClaimPlanV1","requirePreparedComponentCutDeclarationV1","requireRetainedComponentClaimDeclarationV1",code)(check,check,check,check,check,check);
   const authority={...row.prepared?{preparedCut:{}}:{},...row.retained?{retainedClaim:{}}:{}};
   const expected=(db.query("select (?1 != ?2) as checks").get(Number(row.prepared),Number(row.retained)) as {checks:number}).checks;
   for(const route of [()=>plan(authority,{},{},new Set(["fixture"])),()=>declaration(authority,{},{},"Cargo.toml","fixture")]){
    checks=0;
    if(row.expected==="exclusive")expect(route).toThrow("One component source authority required");
    else expect(route).not.toThrow();
    expect(checks,row.id).toBe(expected);
   }
  }
 }finally{db.close();}
});
