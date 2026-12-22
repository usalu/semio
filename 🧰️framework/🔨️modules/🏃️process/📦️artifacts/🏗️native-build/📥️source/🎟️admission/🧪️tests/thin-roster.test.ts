import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {loadProductFunctionsV1} from "../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import {thinAdmittedCargoSelectionV1} from "../🟦️.ts";
import fixture from "./thin-roster.json";

test("thin admitted roster eagerly preserves every ordered row and issued control",async()=>{
 const issued=new WeakMap<object,unknown>(),control={},authority=Object.freeze({cwd:"/workspace",manifest:"/workspace/Cargo.toml",control}),source={startedMs:fixture.startedMs,cargoWorkspace:fixture.cargoWorkspace,graph:{large:true},inputs:fixture.rows.map(row=>({...row}))};issued.set(source,authority);
 let checks=0;const loaded=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["thinAdmittedCargoSelectionV1"],{admittedSelectionsV1:issued,checkResourceLeaseControl:(actual:unknown)=>{expect(actual).toBe(control);checks++;}}),thin=loaded.thinAdmittedCargoSelectionV1(source,control);
 expect(checks).toBeGreaterThan(1);expect(issued.get(thin)).toBe(authority);expect(thin.startedMs).toBe(fixture.startedMs);expect(thin.cargoWorkspace).toBe(fixture.cargoWorkspace);expect("graph" in thin).toBe(false);expect(Object.isFrozen(thin.inputs)).toBe(true);source.inputs.length=0;
 const db=new Database(":memory:");try{const expected=db.query("select json_group_array(json(value)) rows from json_each(?1) order by key").get(JSON.stringify(fixture.rows)) as {rows:string};expect(JSON.stringify([...thin.inputs])).toBe(expected.rows);}finally{db.close();}
 expect(()=>thinAdmittedCargoSelectionV1(source as never,control as never)).toThrow("Actual admitted Cargo selection");
});

test("thin admitted roster rejects wrong controls and cancellation during projection",async()=>{
 const issued=new WeakMap<object,unknown>(),control={},source={startedMs:1,cargoWorkspace:"/workspace",inputs:fixture.rows};issued.set(source,{control});const cancelled=Error("cancelled");let checks=0;
 const loaded=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["thinAdmittedCargoSelectionV1"],{admittedSelectionsV1:issued,checkResourceLeaseControl:()=>{if(++checks===3)throw cancelled;}}),thin=loaded.thinAdmittedCargoSelectionV1;
 expect(()=>thin(source,{})).toThrow("Actual admitted Cargo selection");expect(()=>thin(source,control)).toThrow(cancelled);expect(checks).toBe(3);
});

test("wasm admission passes the exact actual selection and control into projection",async()=>{
 const selection={},control={},storage={},args=["build","--manifest-path","/workspace/Cargo.toml"],environment={MODE:"test"},policy={workspaceRoot:"/workspace",sourceBoundary:{version:1}},calls:unknown[]=[];
 const wasm=new URL("../../../../🕸️wasm-build/🟦️.ts",import.meta.url),loaded=await loadProductFunctionsV1(wasm,["admitWasmCargoSourcesV1"],{admitCargoSelectionV1:async(...value:unknown[])=>{calls.push(value);return selection;},thinAdmittedCargoSelectionV1:(...value:unknown[])=>{calls.push(value);return "thin";}});
 expect(await loaded.admitWasmCargoSourcesV1(args,{cwd:"/workspace",environment,policy,storage,control})).toBe("thin");expect(calls).toEqual([[{workspaceRoot:"/workspace",cwd:"/workspace",args,environment,sourceBoundary:policy.sourceBoundary,storage},control],[selection,control]]);
 await expect(loaded.admitWasmCargoSourcesV1(args,{cwd:"/workspace",environment,policy,control})).rejects.toThrow("Original enforcing WASM compiler store required");
});
