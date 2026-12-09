import {expect,test} from "bun:test";
import {join} from "node:path";
import {casLinksBeyondKeepersV1} from "../../🟦️.ts";
import cases from "./🧫️cases.json" with {type:"json"};

/** 🔗️ Contract: an object with at most one link never reads its keepers (the reclaim and the collector asked a directory read and one `lstat` per holder for every object, minutes of main-thread time on a store of hundreds of thousands), and the count equals an independent Python oracle.
 * @see ../../🟦️.ts */
test("links beyond the keepers equal the Python oracle and keepers are asked only for shared objects",()=>{
 const got=cases.map(row=>{let asked=false;const value=casLinksBeyondKeepersV1(row.links,()=>{asked=true;return row.keepers;});return [value,asked];});
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️cases.json")]).stdout.toString()) as (number|boolean)[][];
 expect(got).toEqual(oracle);
 expect(got.map(row=>row[0])).toEqual(cases.map(row=>row.expect));
 expect(got.map(row=>row[1])).toEqual(cases.map(row=>row.asked));
});
