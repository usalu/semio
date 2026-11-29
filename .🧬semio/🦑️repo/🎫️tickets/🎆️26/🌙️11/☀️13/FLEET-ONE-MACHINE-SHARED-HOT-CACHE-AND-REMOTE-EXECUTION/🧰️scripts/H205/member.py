"""H205: writes the new land member ⚖️suite-law into the stage (rule, fixture, oracle, test)."""
import json,sys
sys.path.insert(0,".")
from stage import Stage
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⚖️suite-law"
s=Stage()
RULE='''import type {LandEntryV1,LandPolicyV1} from "../🟦️.ts";

/** 📐️ The rule of the suite laws as the policy declares it: the staged path suffixes, the test file shape and the law files. @see ../🧬️schema/🔣️.json suiteLaw */
export type LandSuiteLawRuleV1=LandPolicyV1["gates"]["suiteLaw"];
/** 🧭️ Why a landing puts the suite laws under check: a route table, project target file or platform rule changed, or a test file was added, removed or changed. */
export type LandSuiteLawReasonV1="table"|"test-added"|"test-removed"|"test-changed";

const ORDER:readonly LandSuiteLawReasonV1[]=["table","test-added","test-removed","test-changed"];

/** 🧾️ Names every reason the entries of a changeset select the suite laws, in a fixed order; none means the laws are not run. A test file is a path that holds `testSegment` and ends in `testExtension`: written without a base it is added, written over a base it is changed, deleted it is removed, so a move is a removal and an addition. Pure: only the entries and the rule are read.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json the cases and the independent Python reading */
export function landSuiteLawReasonsV1(entries:readonly Pick<LandEntryV1,"path"|"op"|"base">[],rule:LandSuiteLawRuleV1):readonly LandSuiteLawReasonV1[]{
 const found=new Set<LandSuiteLawReasonV1>();
 for(const entry of entries){
  const path="/"+entry.path;
  if(rule.paths.some(suffix=>path.endsWith(suffix)))found.add("table");
  if(path.includes(rule.testSegment)&&path.endsWith(rule.testExtension))found.add(entry.op==="delete"?"test-removed":entry.base===null?"test-added":"test-changed");
 }
 return Object.freeze(ORDER.filter(reason=>found.has(reason)));
}
'''
s.put(L+"/🟦️.ts",RULE)
RULEJSON={"paths":["/🗂️suites/🔣️.json","/📋️project.json"],"testSegment":"/🧪️tests/","testExtension":".ts"}
def e(path,op,base="b"):return {"path":path,"op":op,"base":base if op=="write" or base=="b" else None}
H="1111111111111111111111111111111111111111111111111111111111111111"
cases=[
 ("no entry selects nothing",[],[]),
 ("a product script written over its base selects nothing",[{"path":"lib/🟦️.ts","op":"write","base":H}],[]),
 ("a route table written over its base selects the table reason",[{"path":"lib/🗂️suites/🔣️.json","op":"write","base":H}],["table"]),
 ("a project target file selects the table reason",[{"path":"lib/📋️project.json","op":"write","base":H}],["table"]),
 ("a table that is merely named alike selects nothing",[{"path":"lib/🗂️suites/🔣️.json.md","op":"write","base":H},{"path":"lib/not-🗂️suites/🔣️.json","op":"write","base":H}],[]),
 ("a test file written without a base is added",[{"path":"lib/💓️renewal/🧪️tests/🟦️.ts","op":"write","base":None}],["test-added"]),
 ("a test file written over a base is changed",[{"path":"lib/🧪️tests/🟦️.ts","op":"write","base":H}],["test-changed"]),
 ("a deleted test file is removed",[{"path":"lib/🧪️tests/🟦️.ts","op":"delete","base":H}],["test-removed"]),
 ("a move is a removal and an addition",[{"path":"lib/old/🧪️tests/🟦️.ts","op":"delete","base":H},{"path":"lib/new/🧪️tests/🟦️.ts","op":"write","base":None}],["test-added","test-removed"]),
 ("a fixture beside a test is not a test file",[{"path":"lib/🧪️tests/🧫️fixtures/🔣️.json","op":"write","base":None},{"path":"lib/🧪️tests/🐍️.py","op":"write","base":None}],[]),
 ("a script outside a tests directory is not a test file",[{"path":"lib/tests/🟦️.ts","op":"write","base":None},{"path":"🧪️tests","op":"write","base":None}],[]),
 ("every reason at once keeps the fixed order",[{"path":"lib/🧪️tests/b🟦️.ts","op":"write","base":H},{"path":"lib/🧪️tests/a🟦️.ts","op":"delete","base":H},{"path":"lib/🧪️tests/c🟦️.ts","op":"write","base":None},{"path":"lib/🗂️suites/🔣️.json","op":"write","base":H}],["table","test-added","test-removed","test-changed"]),
]
real=[
 ("the process route table selects the table reason","🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🔣️.json","write",H,["table"]),
 ("the caching project file selects the table reason","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📋️project.json","write",H,["table"]),
 ("the platform evidence rules select the table reason","🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🖥️platforms/🔣️.json","write",H,["table"]),
 ("a new test file of the build library selects the added reason","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💓️renewal/🧪️tests/🟦️.ts","write",None,["test-added"]),
 ("a product file of the build library selects nothing","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💓️renewal/🟦️.ts","write",H,[]),
]
fx={"version":1,"rule":RULEJSON,"cases":[{"name":n,"entries":en,"expected":ex} for n,en,ex in cases],
    "real":[{"name":n,"entries":[{"path":p,"op":op,"base":b}],"expected":ex} for n,p,op,b,ex in real]}
s.put(L+"/🧪️tests/🧫️fixtures/🔣️.json",json.dumps(fx,indent=2,ensure_ascii=False)+"\n")
ORACLE='''"""⚖️ Independent Python reading of the suite law selection: no code of the TypeScript module is used, only the rule document and the entries.

Usage: python3 -I 🐍️.py <rule.json> <cases.json>   cases.json = list of entry lists; prints the reasons of each list.
"""
import json
import sys


def reasons(rule, entries):
    found = set()
    for entry in entries:
        path = "/" + entry["path"]
        if any(path.endswith(suffix) for suffix in rule["paths"]):
            found.add("table")
        if rule["testSegment"] in path and path.endswith(rule["testExtension"]):
            if entry["op"] == "delete":
                found.add("test-removed")
            elif entry["base"] is None:
                found.add("test-added")
            else:
                found.add("test-changed")
    return [reason for reason in ("table", "test-added", "test-removed", "test-changed") if reason in found]


if __name__ == "__main__":
    rule = json.load(open(sys.argv[1], encoding="utf-8"))
    print(json.dumps([reasons(rule, entries) for entries in json.load(open(sys.argv[2], encoding="utf-8"))]))
'''
s.put(L+"/🧪️tests/🐍️oracle/🐍️.py",ORACLE)
s.save()
