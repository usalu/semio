/** 🧬️ Contract: the closed class set of `repo fleet collect` has one source, the Policy of the schema; the CLI parser, the catalogue `--what` values (from which the MCP tool schema derives its enum) and the worker's collectors read it, so no surface refuses a class another accepts. The vectors are language-agnostic JSON; Ajv validates their shape.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import vectors from "./class-set.json" with {type:"json"};
import catalog from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P} from "../🟦️.ts";
import {fleetCollectArgumentsV1} from "../⌨️command/🟦️.ts";
import {realFleetCollectorsV1} from "../🔌️real/🟦️.ts";

const all=[...vectors.routine,...vectors.explicit,vectors.preview];

test("the vectors have the declared shape",()=>{
 const strings={type:"array",items:{type:"string",pattern:"^[a-z][a-z-]*$"},minItems:1,uniqueItems:true};
 expect(new Ajv().validate({type:"object",additionalProperties:false,required:["routine","explicit","preview","collectorKeys"],properties:{routine:strings,explicit:strings,preview:{type:"string"},collectorKeys:strings}},vectors)).toBe(true);
});

test("the schema policy is the class set",()=>{
 expect([...P.classes]).toEqual(vectors.routine);
 expect([...P.explicitClasses]).toEqual(vectors.explicit);
 expect(P.unreferencedPreviewClass).toBe(vectors.preview);
 expect([...FLEET_COLLECT_CLASSES_V1]).toEqual(all);
});

test("the catalogue --what values (the MCP enum) equal the schema classes",()=>{
 const row=(catalog as {flags:{name:string;valueName?:string;operations?:string[]}[]}).flags.find(flag=>flag.name==="--what"&&flag.operations?.includes("fleet"));
 expect(row?.valueName?.split("|")).toEqual(all);
});

test("the CLI parser accepts every class and refuses one outside",()=>{
 for(const name of all){
  const dry=name===vectors.preview?["--dry-run"]:[];
  expect(fleetCollectArgumentsV1(["collect","g1-m01",`--what=${name}`,...dry])).toMatchObject({kind:"request",classes:[name]});
 }
 expect(()=>fleetCollectArgumentsV1(["collect","g1-m01","--what=not-a-class"])).toThrow();
});

test("the worker owns a collector for every requestable class but the preview",()=>{
 expect(Object.keys(realFleetCollectorsV1({root:"/nowhere",environment:{}})).sort()).toEqual([...vectors.collectorKeys].sort());
});
