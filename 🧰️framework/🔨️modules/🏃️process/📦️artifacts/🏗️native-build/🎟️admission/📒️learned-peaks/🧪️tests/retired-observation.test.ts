import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./retired-observation.json" with {type:"json"};
import {olderObservationShapeV1} from "../🟦️.ts";

test("only complete obsolete observations are discarded",()=>{
 const old=schema.definitions.ObservationV1,required=old.required.filter(name=>name!=="peakChargedBytes"&&name!=="pressured"),oracle=new Ajv({strict:true}).compile({...old,required,properties:Object.fromEntries(Object.entries(old.properties).filter(([key])=>key!=="peakChargedBytes"&&key!=="pressured"))});
 for(const row of rows){expect(olderObservationShapeV1(row.row),row.name).toBe(row.retired);expect(oracle(row.row),row.name).toBe(row.retired);}
});
