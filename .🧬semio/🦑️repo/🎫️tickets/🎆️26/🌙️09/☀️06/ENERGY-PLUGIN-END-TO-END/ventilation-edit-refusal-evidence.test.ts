import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {invalidEditChecks, scenario} from "./acceptance/scenarios/79d-ventilation-edit-history.ts";
import evidence from "./site/ventilation-edit-history-evidence.json" with {type:"json"};
import law from "./ventilation-edit-history.fixture.json" with {type:"json"};
const expected = ["English 0% efficiency refused", "English 0% retains preview", "English 101% efficiency refused", "English 101% retains preview", "German 0% efficiency refused", "German 0% retains preview", "German 101% efficiency refused", "German 101% retains preview", "Invalid efficiency retains exported ventilation"];
test("existing release scenario requires every refusal and retention witness",()=>{
 expect(scenario.id).toBe("ventilation-live-edit-history"); expect(new Set(evidence.checks).size).toBe(evidence.checks.length);
 for(const id of expected)expect(evidence.checks).toContain(id);
 for(const name of ["English", "German"] as const)for(const value of [0,101] as const){const ids=invalidEditChecks(name,value);expect(evidence.checks).toContain(ids.refusal);expect(evidence.checks).toContain(ids.preview);}
 const source=readFileSync(new URL("./acceptance/scenarios/79d-ventilation-edit-history.ts",import.meta.url),"utf8");
 for(const token of ['data-notice-code="energy.ventilation.invalid-fan-efficiency"','[role="alert"]','aria-live','preservesVentilation(document, JSON.parse(saved.text))','await language(context, "en")'])expect(source).toContain(token);
 const commands=readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs","utf8");
 for(const name of ["CODE","EN","DE"]){const line=commands.split("\n").find(x=>x.startsWith("pub const FAN_EFFICIENCY_"+name+": &str = "));expect(line).toBeDefined();const literal=line!.slice(line!.indexOf("= ")+2,-1);expect(source).toContain(JSON.parse(literal));}
 const db=new Database(":memory:"),state=law.states[0]!,row=db.query("select (?1 / 3600.0)*?2/(?3/100.0) watts, (?1 / 3600.0)*3600.0/?4 ach").get(state.flowM3h,state.pressurePa,state.efficiencyPercent,law.volumeM3) as {watts:number;ach:number};
 expect(Math.abs(row.watts-state.watts)).toBeLessThan(1e-9);expect(Math.abs(row.ach-state.ach)).toBeLessThan(1e-9);db.close();
});
