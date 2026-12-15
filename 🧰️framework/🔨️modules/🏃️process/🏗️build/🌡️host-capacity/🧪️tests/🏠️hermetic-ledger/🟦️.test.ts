/** 🏠️ Contract: a test process never resolves the capacity ledger of the machine: the directory the host capacity code names is private to the process, below its test scratch.
 * @see ../../../../🧪️testing/🟨️bun/🧹️scratch/📜️script.ts */
import {expect,test} from "bun:test";
import {homedir} from "node:os";
import {join} from "node:path";
import {hostCapacityDirectoryV1} from "../../🎫️gate/📖️status/🟦️.ts";

test("the capacity ledger a test resolves is its own, never the machine's",()=>{
 const directory=hostCapacityDirectoryV1();
 expect(directory.startsWith(join(homedir(),"Library","Caches","semio"))||directory.startsWith(join(homedir(),".cache","semio"))).toBe(false);
 expect(directory.startsWith(process.env.SEMIO_TEST_ARTIFACT_DIR!)).toBe(true);
});
