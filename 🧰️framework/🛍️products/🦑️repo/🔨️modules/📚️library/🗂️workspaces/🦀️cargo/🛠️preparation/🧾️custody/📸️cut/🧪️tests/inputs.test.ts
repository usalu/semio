import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import {bytesToHex} from "@noble/hashes/utils.js";
import {cargoPreparationInputV1} from "../../🟦️.ts";
import {assertCargoPreparationCutInputsV1,assertCargoPreparationCutObservationsV1} from "../🟦️.ts";
import {observeCargoPhysicalV1,type CargoPhysicalObservationsV1} from "../../../👁️witness/🟦️.ts";
import fixture from "./🔣️inputs.json" with {type:"json"};

test("held manifest and configuration bytes match the captured cut",()=>{
 const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),box=mkdtempSync(join(base,"ci-"));
 try{for(const [index,row] of fixture.entries()){const live=join(box,String(index),"l"),cut=join(box,String(index),"c"),put=(root:string,value:string|null)=>{mkdirSync(dirname(join(root,row.path)),{recursive:true});if(value!==null)writeFileSync(join(root,row.path),value);};put(live,row.live);put(cut,row.cut);const input=cargoPreparationInputV1(live,join(live,row.path),"file"),oracle=(value:string|null)=>value===null?null:bytesToHex(sha256(new TextEncoder().encode(value)));expect(input.sha256).toBe(oracle(row.live));expect(oracle(row.live)===oracle(row.cut)).toBe(row.matches);if(row.matches)expect(()=>assertCargoPreparationCutInputsV1(live,cut,[input])).not.toThrow();else expect(()=>assertCargoPreparationCutInputsV1(live,cut,[input])).toThrow();}expect(()=>assertCargoPreparationCutInputsV1(box,box,undefined as never)).toThrow();}finally{rmSync(box,{recursive:true,force:true});}
});

test("held workspace discovery refuses an additional member manifest",()=>{
 const box=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"ro-")),live=join(box,"l"),cut=join(box,"c");
 try{for(const root of [live,cut]){mkdirSync(root);writeFileSync(join(root,"Cargo.toml"),"[workspace]");}const observations:CargoPhysicalObservationsV1=new Map();observeCargoPhysicalV1(observations,"list",live,()=>readdirSync(live,{withFileTypes:true}));expect(()=>assertCargoPreparationCutObservationsV1(live,cut,[...observations.values()])).not.toThrow();mkdirSync(join(cut,"extra"));writeFileSync(join(cut,"extra","Cargo.toml"),"[package]");expect(()=>assertCargoPreparationCutObservationsV1(live,cut,[...observations.values()])).toThrow();expect(()=>assertCargoPreparationCutObservationsV1(live,cut,[])).toThrow();}finally{rmSync(box,{recursive:true,force:true});}
});
