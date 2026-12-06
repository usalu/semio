import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};
import {OwnedCommandFailure} from "../../../../../../🎛️owned-execution/📪️outcome/🟦️.ts";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {cargoRecipeInputsV1} from "../../../../../../🦀️cargo-workspace/🔒️lock/📐️closure/🟦️.ts";
import {recheckCargoGraphFailureV1} from "../🟦️.ts";

test("graph recheck only retries independently proven recipe drift",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:");try{for(const row of fixture.cases){const signal=new AbortController(),cancel=Error("cancel"),changed=concurrentEditV1("bytes","/workspace/Cargo.toml","recipe changed","build"),failure=Error("recipe failed"),cargo=new OwnedCommandFailure("cargo:planning-capture",{version:1,status:101,signal:null}),other=new OwnedCommandFailure("other",{version:1,status:101,signal:null}),death=new OwnedCommandFailure("cargo:planning-capture",{version:1,status:null,signal:"SIGTERM"}),events:string[]=[];const values={success:"ok",cargo101:cargo,other101:other,signal:death,changed,failure,cancel};let result:unknown;try{result=await recheckCargoGraphFailureV1(async()=>{events.push("graph");if(row.graph!=="success")throw values[row.graph as keyof typeof values];return "ok";},async()=>{events.push("recipe");if(row.recipe==="cancel")signal.abort(cancel);else if(row.recipe==="changed"||row.recipe==="failure")throw values[row.recipe];},()=>signal.signal.throwIfAborted());}catch(error){result=error;}expect(result,row.id).toBe(values[row.expected as keyof typeof values]);expect(events.filter(value=>value==="recipe").length,row.id).toBe(row.checks);const oracle=db.query("select case when ? = 'cargo101' then 1 else 0 end n").get(row.graph) as {n:number};expect(row.checks,row.id).toBe(oracle.n);}}finally{db.close();}
});

test("an observed manifest edit triggers the existing bounded build retry",async()=>{
 let version="1.0.0",attempts=0,retries=0;const path="/workspace/Cargo.toml",failure=new OwnedCommandFailure("cargo:planning-capture",{version:1,status:101,signal:null});
 const witness=await cargoRecipeInputsV1([path],[],{async digest(){throw Error("expected manifest projection");},async recheck(){}},undefined,{async read(){return{bytes:new TextEncoder().encode(`[package]\nname="fixture"\nversion="${version}"\n`),before:"stable",after:"stable"};}});
 const value=await retryOnConcurrentEditV1("build",async()=>{attempts++;return recheckCargoGraphFailureV1(async()=>{if(attempts===1){version="2.0.0";throw failure;}return "settled";},()=>witness.recheck(),()=>{});},{sleep:async()=>{},onRetry:()=>{retries++;}});
 expect(value).toBe("settled");expect(attempts).toBe(2);expect(retries).toBe(1);
});
