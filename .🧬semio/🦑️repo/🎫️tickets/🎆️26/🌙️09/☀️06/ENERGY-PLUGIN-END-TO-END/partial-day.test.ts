import {test,expect} from "bun:test";
import Ajv from "ajv";import {Database} from "bun:sqlite";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/";
const fixture=await Bun.file(base+"partial-day.json").json(),schema=await Bun.file(base+"partial-day.schema.json").json();
test("daily coverage and clipped means follow independent hourly oracle",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 for(const c of fixture.cases){const weights=Array.from({length:Math.ceil(c.filled/24)},(_,i)=>Math.min(24,c.filled-i*24));expect(weights).toEqual(c.weights);expect(weights.reduce((a,b)=>a+b,0)).toBe(c.filled);}
 const expanded=fixture.span.samples.flatMap(([_,count,value]:number[])=>Array(count).fill(value)).sort((a:number,b:number)=>b-a);expect(expanded).toHaveLength(25);expect(expanded.filter((x:number)=>x===30)).toHaveLength(1);expect(expanded.filter((x:number)=>x===10)).toHaveLength(24);
 db.exec("create table sample(first integer, count integer, value real)");
 for(const [first,count,value] of fixture.span.samples)db.query("insert into sample values(?,?,?)").run(first,count,value);
 const row=db.query("select sum(value*(min(first+count,?2)-max(first,?1)))*1.0/sum(min(first+count,?2)-max(first,?1)) as mean,min(value) as lo,max(value) as hi from sample where first<?2 and first+count>?1").get(fixture.span.from,fixture.span.to) as any;
 expect(row.mean).toBeCloseTo(fixture.span.mean,12);expect(row.lo).toBe(fixture.span.minimum);expect(row.hi).toBe(fixture.span.maximum);db.close();
});
test("report source uses filled coverage and intersection-weighted means",async()=>{
 const source=await Bun.file(base+"../../🦀️.rs").text();
 expect(source).toContain("figures.hours_filled.saturating_sub(start).min(24)");
 expect(source).toContain("bucket.weighted += value * f64::from(overlap)");
 expect(source).toContain("bucket.weighted / bucket.hours as f64");
});

test("report owner and regression parse",async()=>{const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const p of [base+"../../🦀️.rs",base+"../🦀️.rs"]){const tree=parser.parse(await Bun.file(p).text());expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();});
