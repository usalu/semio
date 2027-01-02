import {test,expect} from "bun:test";
import Ajv from "ajv";
import {cadenceModel,cadenceCsv,cadenceOptions} from "./results-cadence.ts";
import {csv,energyModel} from "./files.ts";
import fixture from "./results-cadence.fixture.json";
import schema from "./results-cadence.schema.json";

test("native model and distinct registrations satisfy schemas",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const base=await Bun.file(energyModel("tests","fixtures","bestest-600","model.json")).json();
 const doc=cadenceModel(base);
 const modelSchema=await Bun.file(energyModel("schema","snapshot","model",".json")).json();
 const ajv=new Ajv({strict:false});const validate=ajv.compile(modelSchema);
 expect(validate(doc.model),JSON.stringify(validate.errors)).toBe(true);
 expect(doc.model.output_variables).toEqual(fixture.registrations);
 expect(new Set(doc.model.output_variables.map(row=>row.name+"|"+row.key)).size).toBe(1);
 expect(new Set(doc.model.output_variables.map(row=>row.name+"|"+row.key+"|"+row.reporting_frequency)).size).toBe(2);
 expect(doc.model.run_period).toMatchObject({start_month:1,start_day:1,end_month:1,end_day:2});
});
test("CSV witness rejects missing or collapsed cadence and incomplete data",()=>{
 const headers=["Hour","Date",...fixture.csvHeaders];
 const lines=[headers,...Array.from({length:48},(_,i)=>[String(i),"2026-01-01",i<24?"10":"20",i<24?"10":"20"])];
 expect(cadenceOptions(fixture.options)).toBe(true);
 expect(cadenceOptions(["Air temperature [°C]","Air temperature [°C]"])).toBe(false);
 expect(cadenceCsv(lines)).toBe(true);
 expect(cadenceCsv([headers.slice(0,3),...lines.slice(1).map(row=>row.slice(0,3))])).toBe(false);
 expect(cadenceCsv([["Hour","Date",fixture.csvHeaders[0],fixture.csvHeaders[0]],...lines.slice(1)])).toBe(false);
 expect(cadenceCsv(lines.slice(0,-1))).toBe(false);
 const broken=structuredClone(lines);broken[5]![3]="99";expect(cadenceCsv(broken)).toBe(false);
 const wrong=structuredClone(lines);wrong[5]![2]="90";expect(cadenceCsv(wrong)).toBe(false);
 const escaped=['Hour,Date,"Zone (#1): Air temperature [°C] · Hourly","Zone (#1): Air temperature [°C] · Daily"',...lines.slice(1).map(row=>row.join(","))].join("\r\n")+"\r\n";
 expect(cadenceCsv(csv(escaped))).toBe(true);
});
