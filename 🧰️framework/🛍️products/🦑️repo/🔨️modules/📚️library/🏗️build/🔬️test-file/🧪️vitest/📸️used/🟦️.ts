import {posix as unix} from "node:path";
import {readTestFilePolicyV1} from "../../🟦️.ts";
import {testFileVitestDeclarationsV1} from "../🟦️.ts";
import type {SnapshotVitestSourcesV1} from "../../../📸️snapshot/🧊️frozen/📋️used/🟦️.ts";

/** 📸️ The Vitest project file and declared configs of the projects that may own a test file, in the shape the snapshot's used sources take; only the test-file path imports it, the snapshot itself never depends on the Vitest loader.
 * @see ../../../📸️snapshot/🧊️frozen/📋️used/🟦️.ts */
export const testFileVitestSourcesV1:SnapshotVitestSourcesV1=(root,file)=>{
 const rules=readTestFilePolicyV1();
 return testFileVitestDeclarationsV1(root,file,rules).map(declaration=>({projectFile:unix.join(declaration.project,rules.vitest.projectFile),configs:declaration.configs.map(config=>unix.join(declaration.project,config))}));
};
