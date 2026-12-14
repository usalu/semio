/** 🧭️ Contract: the typed findings of a Cargo workspace verification validate against their schema, the unhealable ones (two crates claiming one name, a crate without a name) are told from the healable ones, and every finding is said in English and German.
 * @see ../🧬️schema/🔣️.json
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {withProgressSinkV1,renderProgressV1,type ProgressEventV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import {cargoMembershipUnhealableV1,sayCargoMembershipFindingsV1,type CargoMembershipFindingV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🧫️fixtures/🔣️.json" with {type:"json"};

const findings=rows.map(row=>row.finding) as CargoMembershipFindingV1[],python=testPythonV1()??"python3";
const oracle=`
import json,sys
print(json.dumps([row["finding"]["kind"] not in ("nameless","duplicate-name") for row in json.load(sys.stdin)]))
`;

test("every fixture finding validates against the schema and a malformed one does not",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(findings),JSON.stringify(validate.errors)).toBe(true);
 expect(validate([{kind:"order",workspace:"."},{kind:"dangling",workspace:".",member:"x",reason:"gone"}])).toBe(false);
 expect(validate([{kind:"duplicate-name",workspace:".",name:"a",manifests:["only/Cargo.toml"]}])).toBe(false);
});

test("the unhealable findings are the ones a human must decide, and Python agrees",()=>{
 const run=spawnSync(python,["-I","-c",oracle],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const healable=JSON.parse(run.stdout) as boolean[];
 expect(healable).toEqual(rows.map(row=>row.healable));
 expect(cargoMembershipUnhealableV1(findings)).toEqual(findings.filter((_,index)=>!healable[index]));
 expect(cargoMembershipUnhealableV1([])).toEqual([]);
});

test("every finding is said as one error line in both languages",()=>{
 const events:ProgressEventV1[]=[];
 withProgressSinkV1(event=>{events.push(event);},()=>sayCargoMembershipFindingsV1(findings));
 expect(events.map(event=>event.level)).toEqual(rows.map(()=>"error"));
 expect(events.map(event=>renderProgressV1(event,"en"))).toEqual(rows.map(row=>row.en));
 expect(events.map(event=>renderProgressV1(event,"de"))).toEqual(rows.map(row=>row.de));
});
