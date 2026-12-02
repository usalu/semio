import {testFileNeedV1,type TestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";

/** 🏝️ The test files that only the live checkout can verify: the declared needs of each name a condition that is `checkoutOnly` (the laws that read the tracked file set of the checkout, which a land overlay does not carry). A land run does not refuse such a file for its unmet need and does not count it passed either: it runs on the live tree right after the apply and rolls the landing back when red. Keeps the order of `files`, each file once.
 * @see ../../🔬️test-file/🔣️.json */
export function landLiveLawsV1(files:readonly string[],rules:TestFilePolicyV1):readonly string[]{
 const only=new Set(Object.entries(rules.needs.conditions).filter(([,rule])=>(rule as {checkoutOnly?:boolean}).checkoutOnly===true).map(([name])=>name));
 return Object.freeze([...new Set(files)].filter(file=>(testFileNeedV1(file,rules)?.conditions??[]).some(name=>only.has(name))));
}
