/** 🧪️ Loads the actual selection and invocation kernels against their declared task argument schema. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
const root=process.argv[2];
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const from=name=>import(pathToFileURL(join(build,name)).href);
const law=JSON.parse(await readFile(join(build,"🧭️selection/🏃️run-many/🧬️schema/🔣️.json"),"utf8"));
const {parseBuildInvocationV1,resolveBuildSelectionV1}=await from("🧭️invocation/🟦️.ts");
const {buildChangedFilesCommandsV1}=await from("🧭️selection/🟦️.ts");
const args=["run","app:build","--dry-run"];
assert.deepEqual(parseBuildInvocationV1(["--tool=semio",...args],{}),{tool:"semio",args});
assert.deepEqual(resolveBuildSelectionV1(root,args),{args,env:{}});
assert.deepEqual(buildChangedFilesCommandsV1(["affected","--target=build","--base=HEAD","--head=HEAD"]),[
 ["-c","core.fsmonitor=false","diff","--no-renames","--name-only","-z","HEAD","HEAD"],
]);
console.log(JSON.stringify({alreadyDeclaredGitObservation:!!law.definitions.GitObservation,pinnedPlan:!!law.definitions.PinnedPlan,bootAssertions:3}));
