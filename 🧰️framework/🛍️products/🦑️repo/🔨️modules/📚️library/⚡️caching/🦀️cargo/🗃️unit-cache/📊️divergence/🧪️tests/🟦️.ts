/** 📊️ Contract: the divergence report counts the compiled variants of every unit, the variants a class would collapse and the floor with every class equal exactly like an independent Python model, over real lookups of the shared unit cache and over generated ones, ignores dependency, package and root components, and says it in English and German.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {describeDivergenceV1,divergenceReportV1,UNIT_DIVERGENCE_POLICY_V1,type DivergenceLookupV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=requireTestToolV1("python"),oracleFile=join(import.meta.dir,"./🐍️oracle/🐍️.py");
type Model={crates:number;variants:number;extra:number;classes:{name:string;collapsed:number}[];closed:number;floor:number};
const ask=(request:object):unknown=>{const run=spawnSync(python,["-I",oracleFile],{input:JSON.stringify({classes:UNIT_DIVERGENCE_POLICY_V1.classes,...request}),encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const model=(rows:readonly DivergenceLookupV1[])=>ask({rows}) as Model;
const check=(rows:readonly DivergenceLookupV1[],want:Model)=>{const report=divergenceReportV1(rows);expect({crates:report.crates,variants:report.variants,extra:report.extra,closed:report.closed,floor:report.floor,classes:report.classes.map(row=>({name:row.name,collapsed:row.collapsed}))}).toEqual(want);return report;};
const same=(rows:readonly DivergenceLookupV1[])=>check(rows,model(rows));
let seed=1206;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};

test("real lookups of the shared unit cache: the report equals the Python model and every class collapses something",()=>{
 const report=same(fixture.rows as DivergenceLookupV1[]);
 expect(report.variants).toBeGreaterThan(report.crates);
 expect(report.floor).toBeLessThan(report.closed);
 expect(report.closed).toBeLessThan(report.variants);
 expect(report.classes.map(row=>row.name)).toEqual(UNIT_DIVERGENCE_POLICY_V1.classes.map(row=>row.name));
 expect(report.classes.filter(row=>row.collapsed>0).length).toBeGreaterThanOrEqual(3);
 expect(report.classes.find(row=>row.name==="frame")!.rules).toEqual(["frame-name","source-spelling"]);
 expect(report.classes.find(row=>row.name==="emit")!.rules).toEqual([]);
});

test("300 generated sets of lookups (hits, other targets, dependency and root components that never count) equal the Python model",()=>{
 const sets=Array.from({length:300},()=>{
  const names=["args.remap","args.codegen","args.kind","args.features","source","toolchain","env:⟨recorded-name⟩","extern:dep","env:CARGO_PKG_VERSION","roots"],rows:DivergenceLookupV1[]=Array.from({length:next(40)},()=>({crate:"c"+next(5),outcome:next(5)===0?"local-hit":"miss",components:Object.fromEntries(names.filter(()=>next(5)>0).map(name=>[name,String(next(3))])),...next(3)===0?{values:{"args.target":"wasm32-wasip2"}}:{}}));
  return rows;
 });
 const want=ask({batch:sets}) as Model[];
 sets.forEach((rows,at)=>check(rows,want[at]!));
});

test("only a miss counts, dependency, package and root components never separate two variants, a target is a unit of its own",()=>{
 const row=(components:Record<string,string>,extra:Partial<DivergenceLookupV1>={}):DivergenceLookupV1=>({crate:"a",outcome:"miss",components,...extra});
 const report=divergenceReportV1([row({source:"1","extern:b":"1",roots:"1","env:CARGO_PKG_NAME":"x"}),row({source:"1","extern:b":"2",roots:"2","env:CARGO_PKG_NAME":"y"}),row({source:"1"},{outcome:"local-hit"}),row({source:"1"},{values:{"args.target":"wasm32-wasip2"}})]);
 expect({crates:report.crates,variants:report.variants,extra:report.extra}).toEqual({crates:2,variants:2,extra:0});
 expect(divergenceReportV1([])).toEqual({crates:0,variants:0,extra:0,classes:UNIT_DIVERGENCE_POLICY_V1.classes.map(row=>({name:row.name,rules:row.rules,collapsed:0})),closed:0,floor:0});
});

test("the report reads in English and in German, names the closing rules and the open classes",()=>{
 const report=divergenceReportV1([{crate:"a",outcome:"miss",components:{"args.codegen":"1","args.kind":"1"}},{crate:"a",outcome:"miss",components:{"args.codegen":"2","args.kind":"1"}},{crate:"b",outcome:"miss",components:{"args.kind":"1"}},{crate:"b",outcome:"miss",components:{"args.kind":"2"}}]);
 const en=describeDivergenceV1(report,"en"),de=describeDivergenceV1(report,"de");
 expect(en[0]).toBe("4 compiled variants of 2 crates (units of one crate, target and features): 2 are the same unit compiled again under another key");
 expect(en).toContain("profile (lto, strip): 1 variants collapse; closed by the canonical rules lto-unoptimized, strip-unlinked");
 expect(en).toContain("request kind (check against build, metadata embedding): 1 variants would collapse; still open");
 expect(en.at(-2)).toBe("with the canonical rules in force 3 variants remain (25 % fewer)");
 expect(en.at(-1)).toBe("with every class equal 2 variants remain (50 % fewer)");
 expect(de[0]).toContain("4 uebersetzte Varianten von 2 Crates");
 expect(de).toContain("Profil (lto, strip): 1 Varianten fallen zusammen; geschlossen durch die kanonischen Regeln lto-unoptimized, strip-unlinked");
 expect(de.at(-2)).toBe("mit den kanonischen Regeln in Kraft bleiben 3 Varianten (25 % weniger)");
 expect(de.at(-1)).toBe("bei gleicher Klasse jeder Art blieben 2 Varianten (50 % weniger)");
 expect(de.length).toBe(en.length);
});
