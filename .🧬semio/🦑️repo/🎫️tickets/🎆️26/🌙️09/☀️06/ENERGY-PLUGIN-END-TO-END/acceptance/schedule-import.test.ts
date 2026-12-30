import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {energyModel} from "./files.ts";
import {exactScheduleImport, type ScheduleCase} from "./schedule-import.ts";

test("mounted neutral cases require exactly the valid zero schedule and gain", () => {
  const file=energyModel("io", "import", "deserializers", "artifacts", "epjson", "25.2", "any", "tests", "schedule-identity", "schedule-cases.json");
  const rows: ScheduleCase[]=JSON.parse(readFileSync(file,"utf8")).cases;
  for(const name of ["zero valid and missing isolated", "fold duplicate does not capture"]) {
    const fixture=rows.find(row=>row.name===name)!;
    expect(fixture).toBeDefined();
    const value={model:{zones:[{id:1}],schedules:{constants:[{id:0,value:0.75}]},lighting:[{zone_id:1,schedule_id:0,watts_per_area:8}]}};
    expect(exactScheduleImport(value,fixture)).toBe(true);
    expect(exactScheduleImport({...value,model:{...value.model,lighting:[...value.model.lighting,...value.model.lighting]}},fixture)).toBe(false);
    expect(exactScheduleImport({...value,model:{...value.model,lighting:[{...value.model.lighting[0]!,schedule_id:1}]}},fixture)).toBe(false);
    expect(exactScheduleImport({...value,model:{...value.model,schedules:{constants:[{id:0,value:0}]} }},fixture)).toBe(false);
  }
});
