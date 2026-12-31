import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
import {scenario} from "./acceptance/scenarios/79d-ventilation-edit-history.ts";
const read=(name:string)=>JSON.parse(readFileSync(resolve(import.meta.dir,name),"utf8"));
const law=read("ventilation-edit-history.fixture.json"), validate=new Ajv2020().compile(read("ventilation-edit-history.schema.json"));
if(!validate(law))throw Error(JSON.stringify(validate.errors));
const sql=new Database(":memory:").query("SELECT (?1 / 3600.0) * 3600.0 / ?4 AS ach, (?1 / 3600.0) * ?2 / (?3 / 100.0) AS watts");
for(const [index,state] of law.states.entries()) {const actual=sql.get(state.flowM3h,state.pressurePa,state.efficiencyPercent,law.volumeM3) as {ach:number;watts:number};for(const key of ["ach","watts"] as const)if(Math.abs(actual[key]-state[key])>5.1e-10)throw Error("state "+index+" "+key+": "+actual[key]+" != "+state[key]);}
const base=resolve(process.cwd(),"✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"), mutation=resolve(base,"🧬️schema/🧬️mutations/🌪️ventilation");
for(const [folder,field,parameter,factor] of [["🚿️change-design-flow","design_flow_m3_s","newDesignFlowM3S",3600],["🎈️change-fan-delta-pressure","fan_delta_pressure_pa","newFanDeltaPressurePa",1],["💠️change-fan-total-efficiency","fan_total_efficiency","newFanTotalEfficiency",100]] as const) {const doc=JSON.parse(readFileSync(resolve(mutation,folder,"🧬️schema/🔣️.json"),"utf8"));if(doc["x-semio-energy-operation"].field!==field || (doc.properties[parameter]["x-semio-ui"].displayFactor ?? 1)!==factor)throw Error("schema drift: "+field);}
const entities=readFileSync(resolve(base,"✏️editor/📌️panels/🔍️inspection/🗂️entities/🦀️.rs"),"utf8"), helpers=readFileSync(resolve(import.meta.dir,"acceptance/model.ts"),"utf8"), draft=readFileSync(resolve(import.meta.dir,"acceptance/scenarios/79d-ventilation-edit-history.ts"),"utf8");
for(const token of ['format!("entity.{}", field.name)','format!("{row_id}.input")','value * input.factor','Trigger::Commit','format!("{ROOT}.ventilation")'])if(!entities.includes(token))throw Error("inspector drift: "+token);
for(const token of ['row.key === "64"','await undo(context)','await redo(context)','ventilation.ach','ventilation.fan'])if(!draft.includes(token))throw Error("draft missing: "+token);
if(!helpers.includes('element.id.lastIndexOf("␟")') || !helpers.includes('keyboard.press(MOD + "+z")') || !helpers.includes('keyboard.press(MOD + "+Shift+z")'))throw Error("identity or history helper drift");
if(scenario.id!=="ventilation-live-edit-history" || typeof scenario.run!=="function")throw Error("scenario export");
console.log("PASS "+law.states.length+" SQLite vectors, schema bindings, source selectors, and import; no browser launched");
