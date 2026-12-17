import {expect,test} from "bun:test";
import Ajv from "ajv";
import growthRows from "./🔣️graph-growth.json";
import {graphGrowthFitsV1} from "../📐️elastic/🟦️.ts";
import rows from "./🔣️graph-successor.json";
import policy from "../🔣️policy.json";
import {graphSuccessorImprovesV1} from "../📐️elastic/🟦️.ts";

test("graph reset needs materially larger funded successor",()=>{const validate=new Ajv().compile({type:"array",items:{type:"object",required:["hostGiB","mountedGiB","grownGiB","reset"],properties:{hostGiB:{type:"number"},mountedGiB:{type:"number"},grownGiB:{type:"number"},reset:{type:"boolean"}},additionalProperties:false}});expect(validate(rows)).toBe(true);for(const row of rows){const g=1073741824;expect(graphSuccessorImprovesV1(policy.elastic.graph,row.mountedGiB*g,row.hostGiB*g,row.grownGiB*g)).toBe(row.reset);}});

test("graph growth keeps the host hard floor",()=>{for(const r of growthRows){const g=1073741824;expect(graphGrowthFitsV1(r.host*g,r.hard*g,r.target*g,r.current*g)).toBe(r.allowed);}});
