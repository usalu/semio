import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {greenInstallSourcePolicyV1,runGreenInstallSourceV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {requireGreenAdoptionV1} from "../🟦️.ts";
import rows from "./source-policy.json" with {type:"json"};

test("install source policy preserves strict selection and bounded failure",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){
  const oracle=db.query("select ?1 in ('green','green-only','adopt','heal') as select_mode, ?1 in ('green','adopt') as heal, ?1 = 'adopt' as waive, ?1 in ('adopt','green-only') as refuse, ?1 <> 'green-only' as replay").get(row.source) as {select_mode:number;heal:number;waive:number;refuse:number;replay:number};
  const expected={select:!!oracle.select_mode,heal:!!oracle.heal,waive:!!oracle.waive,refuse:!!oracle.refuse,replay:!!oracle.replay};
  expect({select:row.select,heal:row.heal,waive:row.waive,refuse:row.refuse,replay:row.replay}).toEqual(expected);
  expect(greenInstallSourcePolicyV1(row.source)).toEqual(expected);
  for(const state of ["current","adopted"] as const)expect(requireGreenAdoptionV1(row.source,{state})).toBe(true);
  if(row.refuse)expect(()=>requireGreenAdoptionV1(row.source,{state:"build",reason:"unrestorable"},{environment:{SEMIO_LANGUAGE:"en"}})).toThrow(/unrestorable/u);
  else expect(requireGreenAdoptionV1(row.source,{state:"build",reason:"unrestorable"})).toBe(false);
 }}finally{db.close();}
});

test("release dispatch never heals or compiles a refused strict selection",async()=>{
 for(const reason of ["none","incompatible","unrestorable","noContracts"]){
  const calls:string[]=[];
  await expect(runGreenInstallSourceV1("green-only",{adopt:async()=>{calls.push("adopt");return {state:"build" as const,reason};},heal:async adoption=>{calls.push("heal");return adoption;},accept:adoption=>requireGreenAdoptionV1("green-only",adoption,{environment:{SEMIO_LANGUAGE:"en"}}),build:async()=>{calls.push("build");}})).rejects.toThrow(reason);
  expect(calls).toEqual(["adopt"]);
 }
 const calls:string[]=[];
 await runGreenInstallSourceV1("green-only",{adopt:async()=>{calls.push("adopt");return {state:"adopted" as const};},heal:async adoption=>{calls.push("heal");return adoption;},accept:adoption=>requireGreenAdoptionV1("green-only",adoption),build:async()=>{calls.push("build");}});
 expect(calls).toEqual(["adopt"]);
});
