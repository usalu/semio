/** 🧟️ Contract: a state root of the machine is removed only when nothing names it and nothing wrote below it for the declared age; the decision table equals an independent Python model.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ORPHAN_STATE_ROOT_POLICY_V1,orphanStateRootVerdictV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",minimum=schema.policy.minimumAgeMilliseconds,counts=[null,0,1],bools=[false,true];
const facts=bools.flatMap(own=>bools.flatMap(table=>bools.flatMap(referenced=>[null,0,3].flatMap(links=>counts.flatMap(pointers=>[0,1].flatMap(leases=>counts.flatMap(holders=>[0,minimum-1,minimum].map(ageMs=>({own,table,referenced,links,pointers,leases,holders,ageMs})))))))));

test("the policy equals the schema",()=>{expect(ORPHAN_STATE_ROOT_POLICY_V1).toEqual(schema.policy);});

test("the decision table equals an independent Python model on every combination",()=>{
 const model=`import json,sys
minimum=int(sys.argv[1])
def verdict(f):
    if f["own"]: return ["keep","own"]
    if not f["table"]: return ["keep","table-unknown"]
    if f["referenced"]: return ["keep","referenced"]
    if f["links"] is None or f["pointers"] is None or f["leases"] is None: return ["keep","consumers-unknown"]
    if f["links"]>0: return ["keep","linked"]
    if f["pointers"]>0: return ["keep","pointed"]
    if f["leases"]>0: return ["keep","leased"]
    if f["holders"] is None: return ["keep","holders-unknown"]
    if f["holders"]>0: return ["keep","held"]
    if f["ageMs"]<minimum: return ["keep","young"]
    return ["remove","stale"]
print(json.dumps([verdict(row) for row in json.load(sys.stdin)]))
`;
 const run=spawnSync(python,["-I","-c",model,String(minimum)],{input:JSON.stringify(facts),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as string[][];
 expect(facts.length).toBeGreaterThan(1000);
 facts.forEach((row,index)=>{const verdict=orphanStateRootVerdictV1(row);expect([verdict.action,verdict.reason],JSON.stringify(row)).toEqual(expected[index]);});
});
