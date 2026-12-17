import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./refusal-source.json" with {type:"json"};
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {laneGrowthRefusalKeyV1} from "../📐️physical-headroom.ts";

test("refusal describes the limiting capacity in both languages",()=>{
 using db=new Database(":memory:");
 for(const row of cases){const key=laneGrowthRefusalKeyV1(row.hostBound),oracle=db.query("select case when ? then 'laneGrowthPhysicalRefused' else 'laneGrowthRefused' end as key").get(Number(row.hostBound)) as {key:string};expect(key).toBe(row.key);expect(key).toBe(oracle.key);for(const language of ["en","de"] as const){const message=schema.definitions.Messages.const[key][language];for(const field of ["{image}","{freeGib}","{floorGib}","{growthGib}","{shortfallGib}"])expect(message).toContain(field);if(row.hostBound)expect(message).not.toContain("{volumeGib}");}}
});
