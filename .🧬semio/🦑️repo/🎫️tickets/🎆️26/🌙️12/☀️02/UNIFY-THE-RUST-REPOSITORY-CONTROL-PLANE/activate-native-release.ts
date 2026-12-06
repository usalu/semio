import {verifyToolDispatch} from "./verify-installed-tool.mjs";
import assert from "node:assert/strict";
import {join} from "node:path";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";

import {withReleaseInstallationInvocation} from "./with-release-installation.ts";
const [root, interfaceReport, plannerReport] = process.argv.slice(2);
assert(root && interfaceReport && plannerReport, "Two completed release acceptance reports required");
const interfaces = ["command-help","build-queries","graph-channel","verify-guarded-bun-public.mjs","verify-installed-tool.mjs","verify-build-routes.mjs","verify-case-mcp.mjs","verify-mcp-sdk.mjs","verify-mcp-roots.mjs","verify-domain-mcp-roots.mjs","verify-mcp-ticket-lifecycle.mjs","public-cas-status","live-tool-inventory","mcp-dry-run","mcp-native-port","mcp-dashboard-activity","mcp-stage-sdk","startup"];
const planner = ["affected","plan-arguments","path-refusals","import-plan","table-plan","members","path-components","test-selection","test-alias","empty-execution","execution-arguments"];
function accepted(path:string, names:string[]){
 const report=JSON.parse(readFileSync(path,"utf8"));
 assert.deepEqual(Object.keys(report.checks).sort(),[...names].sort());
 for(const name of names)assert.equal(report.checks[name].exit,0,name);
 assert.deepEqual(report.subject,report.finalSubject,"Release changed during acceptance");
 for(const key of ["binaryDigest","receiptDigest"])assert.match(report.subject[key],/^[a-f0-9]{64}$/);
 return {binaryDigest:report.subject.binaryDigest,receiptDigest:report.subject.receiptDigest};
}
const expectedRelease=accepted(interfaceReport,interfaces);
assert.deepEqual(expectedRelease,accepted(plannerReport,planner),"Acceptance reports refer to different releases");
assert.equal(process.env.SEMIO_BUILD_MODE,"release");
assert(!process.env.REPO_MCP_BIN && !process.env.REPO_CLI_BIN);
const load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const modules="🧰️framework/🛍️products/🦑️repo/🔨️modules/", framework="🧰️framework/🔨️modules/";
const owner=join(root,modules,"💻️client/🔌️mcp");
const routing=await load(framework+"🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {canonicalMcpBinV1}=await load(modules+"📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts");
const {installNativeRepoV1}=await load(modules+"💻️client/🔌️mcp/📥️installation/🟦️.ts");
const {captureInstalledFrontendProofV1,assertSameInstalledFrontendProofV1}=await load(modules+"📚️library/🧪️testing/📦️installed-frontend/🟦️.ts");
const run=async(invocation:Parameters<typeof routing.createIssuedResourceControlV1>[0])=>{
 const control=routing.createIssuedResourceControlV1(invocation,"repo:release-publication",0);
 const published=canonicalMcpBinV1(root,"release");
 await installNativeRepoV1({root:owner,repoRoot:root,invocation,control,expectedRelease});
 const proof=await captureInstalledFrontendProofV1(root,control,process.env);
 assert(proof.dispatcher,"Physical installed dispatcher required");
 verifyToolDispatch(proof.dispatcher.path,root);
 const after=await captureInstalledFrontendProofV1(root,control,process.env);
 assertSameInstalledFrontendProofV1(proof,after);
 assert.equal(proof.record.digest,expectedRelease.binaryDigest);
 assert(proof.releaseReceipt,"Immutable installed source receipt required");
 assert.equal(proof.releaseReceipt.digest,expectedRelease.receiptDigest);
 assert.equal(proof.record.backendDigest,null);
 assert.equal(proof.record.source,published);
 console.log(JSON.stringify({executable:proof.dispatcher.path,generation:proof.record.executable,digest:proof.record.digest,sourceReceipt:proof.releaseReceipt.digest,mode:proof.record.mode}));
};
await withReleaseInstallationInvocation(root,run);
