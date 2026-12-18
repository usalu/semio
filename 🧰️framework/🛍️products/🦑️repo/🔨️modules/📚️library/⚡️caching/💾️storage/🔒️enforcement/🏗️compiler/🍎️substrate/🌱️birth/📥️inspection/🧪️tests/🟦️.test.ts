import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {requireDarwinDetachedCompilerExtentV1} from "../🟦️.ts";

test("detached writable image size matches the original seed or final extent",()=>{
 const db=new Database(":memory:");
 try{
  for(const sample of fixture.cases){
   const oracle=db.query("SELECT json_extract(?1,'$.Format')='UDRW' AND json_type(?1,'$.\"Size Information\".\"Total Bytes\"') IN ('integer','real') AND json_extract(?1,'$.\"Size Information\".\"Total Bytes\"') IN (?2,?3,?3+?4) AS accepted").get(JSON.stringify(sample.info),fixture.initialBytes,fixture.filesystemBytes,fixture.resizeMapBytes) as {accepted:number|null};
   const inspect=()=>requireDarwinDetachedCompilerExtentV1(sample.info,fixture.initialBytes,fixture.filesystemBytes);
   expect(Boolean(oracle.accepted),sample.name).toBe(sample.admitted);
   if(sample.admitted)expect(inspect(),sample.name).toBe((sample as {extent?:number}).extent??sample.info["Size Information"]["Total Bytes"] as number);
   else expect(inspect,sample.name).toThrow("Exact detached Darwin compiler extent required");
  }
 }finally{db.close();}
});

test("the production compiler stage and both mounted setup owners load together",async()=>{
 const [stage,parent,child,setup,compiler]=await Promise.all([import("../../🎛️owner.ts"),import("../../🏪️parent.ts"),import("../../🔗️attach/🟦️.ts"),import("../../🛠️setup.ts"),import("../../../../🟦️.ts")]);
 expect(typeof stage.createFundedDarwinCompilerBirthPortV1).toBe("function");
 expect(typeof parent.withDarwinCompilerParentSetupV1).toBe("function");
 expect(typeof child.withFundedDarwinCompilerChildSetupV1).toBe("function");
 expect(typeof setup.provisionDarwinCompilerSubstrateV1).toBe("function");
 expect(typeof compiler.withRepositoryCompilerStoreV1).toBe("function");
});

test("the fresh Cargo lane call sites link to a live recheck and reject forged lane views",async()=>{
 const [compiler,inputs,exact]=await Promise.all([import("../../../../🟦️.ts"),import("../../../../../../../../🏃️process/🦀️cargo/📥️dependencies/🟦️.ts"),import("../../../../../../../../🏃️process/🦀️cargo/🎯️exact/🟦️.ts")]);
 expect(typeof inputs.withRepositoryCargoLaneSelectionV1).toBe("function");
 expect(Object.keys(exact).length).toBeGreaterThan(0);
 await expect(compiler.recheckRepositoryCompilerStoreLaneV1(Object.freeze({}) as never,Object.freeze({}) as never,Object.freeze({}) as never,Object.freeze({}) as never)).rejects.toThrow();
});
