import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./ventilation-efficiency-diagnostic.fixture.json" with {type:"json"};
import schema from "./ventilation-efficiency-diagnostic.schema.json" with {type:"json"};
test("invalid ventilation efficiency is diagnosed in both languages",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 const db=new Database(":memory:"),sql=db.query("select not (?1 > 0 and ?1 <= 1) as invalid");
 for(const row of fixture.cases) expect(Boolean((sql.get(row.efficiency) as {invalid:number}).invalid)).toBe(row.invalid);
 const src=readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🗂️entities/🦀️.rs","utf8");
 for(const phrase of ["ventilation.efficiency-invalid","Fan efficiency must be greater than 0% and at most 100%","Der Ventilatorwirkungsgrad muss größer als 0 % und höchstens 100 % sein"]) expect(src).toContain(phrase);
 expect(src).toContain("!ventilation.fan_total_efficiency.is_finite() || !(0.0 < ventilation.fan_total_efficiency && ventilation.fan_total_efficiency <= 1.0)");
 db.close();
});

test("draft exercises percentage edits through the public mutation", async()=>{
 const draft=await import("./acceptance/ventilation-invalid-efficiency-draft.ts");
 expect(draft.scenario.id).toBe("ventilation-invalid-efficiency-draft");expect(typeof draft.scenario.run).toBe("function");
 const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
 const mutation=JSON.parse(readFileSync(base+"/🧬️schema/🧬️mutations/🌪️ventilation/💠️change-fan-total-efficiency/🧬️schema/🔣️.json","utf8"));
 const field=mutation.properties.newFanTotalEfficiency;expect(field["x-semio-ui"].displayFactor).toBe(100);expect(field.exclusiveMinimum).toBe(0);expect(field.maximum).toBe(1);
 const sql=new Database(":memory:");for(const value of [0,101])expect((sql.query("select (?1 / 100.0 > 0 and ?1 / 100.0 <= 1) as valid").get(value) as {valid:number}).valid).toBe(0);sql.close();
 const scenario=readFileSync(new URL("./acceptance/ventilation-invalid-efficiency-draft.ts",import.meta.url),"utf8");
 for(const part of ["data-semio-transient-notice","entity.fan_total_efficiency.input","preservesVentilation(source,JSON.parse(saved.text))"])expect(scenario).toContain(part);
});
