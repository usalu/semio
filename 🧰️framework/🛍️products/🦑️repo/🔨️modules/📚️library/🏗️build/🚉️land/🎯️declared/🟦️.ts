import {processTestProtocolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {testFileImportedRunnerV1} from "../../🔬️test-file/🧭️runner/🟦️.ts";
import type {TestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";

const importers=processTestProtocolV1.importPatterns.map(pattern=>new RegExp(pattern,"u"));

/** 🎯️ Whether a written source under a `🧪️tests` folder is a test file of the suites: it imports a test API (the discovery rule of the suite tables, or a runner import the test-file policy declares) and no suite table names it a helper (a child program a test starts). Every other `.ts` there (a helper, a harness, a fixture module) is no test and has no runner, so a stage that edits one selects the tests that import it instead of running it.
 * @see ../../🔬️test-file/🔣️.json */
export function landTestSourceV1(path:string,text:string,helpers:ReadonlySet<string>,rules:Pick<TestFilePolicyV1,"runners">):boolean{
 if(!path.includes("/"+processTestProtocolV1.testDirectory+"/")||!path.endsWith(processTestProtocolV1.extension)||helpers.has(path))return false;
 return importers.some(pattern=>pattern.test(text))||testFileImportedRunnerV1(text,rules)!=="none";
}
