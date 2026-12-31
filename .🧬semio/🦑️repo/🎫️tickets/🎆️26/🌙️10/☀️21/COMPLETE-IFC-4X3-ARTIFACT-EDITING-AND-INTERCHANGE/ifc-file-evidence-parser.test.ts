/** 🧪 Rejects incomplete, ambiguous or misattributed Bun evidence. */
import {expect,test} from "bun:test";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
const headings=["ticket/a.test.ts:","ticket/b.test.ts:"];
const output=`bun test v1.4.2 (abc)

ticket/a.test.ts:
(pass) unchanged [1.00ms]

ticket/b.test.ts:
(fail) first [5000.00ms]
(fail) second [5000.00ms]

2 tests failed:
(fail) first [5000.00ms]
(fail) second [5000.00ms]

 1 pass
 2 fail
 6 expect() calls
Ran 3 tests across 2 files. [1.00s]
`;
test("only complete results with attributed failures can replace a file",()=>{const result=parseFileEvidence(output,headings,headings[1]);expect(result.pass).toBe(1);expect(result.fail).toBe(2);for(const altered of [output.replace("ticket/a.test.ts:","ticket/other.test.ts:"),output.replace("ticket/a.test.ts:\n", ""),output.replace("(pass) unchanged", "(skip) unchanged"),output.replace(" 1 pass", " 2 pass"),output.replace("across 2 files", "across 3 files"),output.replace("2 tests failed:","1 tests failed:"),output.replace("(fail) second [5000.00ms]\n\n 1 pass", "(fail) unknown [5000.00ms]\n\n 1 pass"),output.replace("(pass) unchanged [1.00ms]", "(fail) unchanged [1.00ms]").replace("2 tests failed:\n", "3 tests failed:\n(fail) unchanged [1.00ms]\n").replace(" 1 pass", " 0 pass").replace(" 2 fail", " 3 fail"),output.replace("(pass) unchanged", "(fail) unchanged"),output.replace(" 2 fail", " 1 fail"),output.replace(" 6 expect() calls", " 6 expect() calls\n 1 skip"),output.replace("ticket/b.test.ts:","ticket/b.test.ts:\nticket/b.test.ts:"),output+"\n# Unhandled error between tests\n"])expect(()=>parseFileEvidence(altered,headings,headings[1])).toThrow()});

test("Bun can omit the elapsed duration from a complete passing row",()=>{
  const fast=output.replace("(pass) unchanged [1.00ms]", "(pass) unchanged");
  const parsed=parseFileEvidence(fast,headings,headings[1]);
  expect(parsed.files.get(headings[0]!)?.names).toEqual(["unchanged"]);
  expect(parsed.pass).toBe(1);
  expect(()=>parseFileEvidence(fast.replace("(pass) unchanged", "(pass) "),headings,headings[1])).toThrow();
  expect(()=>parseFileEvidence(fast.replace("(pass) unchanged", "(pass) unchanged\n(pass) unchanged"),headings,headings[1])).toThrow();
});
