import type {LandEntryV1,LandPolicyV1} from "../🟦️.ts";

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
