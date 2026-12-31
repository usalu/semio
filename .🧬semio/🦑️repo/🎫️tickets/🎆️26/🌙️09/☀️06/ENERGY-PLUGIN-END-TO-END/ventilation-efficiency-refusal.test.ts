import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {faultNotice} from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts";
import fixture from "./ventilation-efficiency-diagnostic.fixture.json" with {type:"json"};
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor",read=(p:string)=>readFileSync(base+"/"+p,"utf8");
test("fan edit rejection has a declared bilingual shell notice",()=>{
 const commands=read("🎮️commands/🦀️.rs"),declaration=read("📄️natural-file/🦀️.rs"),reducer=read("🧮️reduce-and-helpers/🦀️.rs"),catalogue=read("🕹️interaction/🗂️catalogue/🦀️.rs");
 const value=(n:string)=>{const s=commands.match(new RegExp(`^pub const FAN_EFFICIENCY_${n}: &str = ("[^"]+");$`,"mu"))?.[1];expect(s).toBeDefined();return JSON.parse(s!)};
 const code=value("CODE"),en=value("EN"),de=value("DE");expect(code).toBe("energy.ventilation.invalid-fan-efficiency");
 expect(declaration).toContain("(FAN_EFFICIENCY_CODE, LocalizedLabel::native(FAN_EFFICIENCY_EN, FAN_EFFICIENCY_DE))");
 expect(reducer).toContain("catalogue::fan_efficiency_admissible(value)");expect(catalogue).toContain('setter_of("mechanical_ventilations", "fan_total_efficiency")');
 const defs=[{code,label:{native:{en,de},common:{en,de},reuse:{en,de}}}];for(const [locale,text] of [["en",en],["de",de]] as const)expect(faultNotice({code},defs,"native",locale)).toEqual({code,text});
 const sql=new Database(":memory:");for(const row of fixture.cases)expect(Boolean((sql.query("select not (?1 > 0 and ?1 <= 1) as bad").get(row.efficiency) as {bad:number}).bad)).toBe(row.invalid);sql.close();
});
