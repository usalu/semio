/** ⏱️ The TypeScript twin of the apply-throughput fixture: its generator derives the same final tree and digest as the Python oracle and the Rust test (which applies the journal and measures the rate), so the three implementations agree on what the joiner has to reach.
 * @see ./🧫️fixtures/⏱️apply-throughput.json
 * @see ./⏱️throughput.rs */
import {createHash} from "node:crypto";
import {expect,test} from "bun:test";
import fixture from "./🧫️fixtures/⏱️apply-throughput.json" with {type:"json"};

const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const pathOf=(p:number,directories:number):string=>`d${p%directories}/e${p%7}/f${p}.txt`;
const contentOf=(i:number):string=>`content ${i} ${"x".repeat(i%50)}`;

test("the synthetic journal of the apply-throughput fixture folds to the declared tree",()=>{
 const unique=Math.floor(fixture.events*(100-fixture.supersededPercent)/100),last=new Map<number,number>();
 for(let i=0;i<fixture.events;i++)last.set(i%unique,i);
 const rows=[...last].map(([p,i])=>[pathOf(p,fixture.directories),contentOf(i)] as const).sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0);
 expect(unique).toBe(fixture.expected.uniquePaths);
 expect(sha(rows.map(([path,text])=>`${path}\t${sha(text)}\n`).join(""))).toBe(fixture.expected.treeDigest);
 expect(fixture.floorEventsPerSecond).toBeGreaterThan(0);
});
