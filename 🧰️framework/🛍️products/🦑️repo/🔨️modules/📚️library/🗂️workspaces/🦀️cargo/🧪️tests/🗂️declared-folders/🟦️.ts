/** 🗂️ Contract: a folder declared in `exclude-patterns` covers every nested workspace beneath it, so those get no exclusion row of their own; Python's path arithmetic answers the same cases.
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cargoUncoveredChildrenV1} from "../../🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json" with {type:"json"};

const oracle=`
import json,sys
from pathlib import PurePosixPath as P
def covered(child,declared):
    return any(not set("*?[{")&set(folder) and P(folder) in P(child).parents for folder in declared)
print(json.dumps([[c for c in row["children"] if not covered(c,row["declared"])] for row in json.load(sys.stdin)]))
`;

test("children beneath a declared folder need no row of their own, and Python agrees",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I","-c",oracle],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 for(const row of rows)expect([...cargoUncoveredChildrenV1(row.children,row.declared)],row.id).toEqual(row.expected);
 expect(JSON.parse(run.stdout)).toEqual(rows.map(row=>row.expected));
});
