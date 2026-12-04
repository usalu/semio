/** 📦 Publish an independently verified frontend and backend via the repository installer. */
import {createHash} from "node:crypto";
import {readFileSync, realpathSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [checkout, candidate] = process.argv.slice(2);
const root = realpathSync(checkout), pair = realpathSync(candidate);
const framework = join(root, "🧰️framework/🔨️modules");
const modules = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules");
const library = join(modules, "📚️library");
const moduleDir = join(modules, "💻️client/🔌️mcp");
const load = (directory, path) => import(pathToFileURL(resolve(directory, path)).href);
const {issueRepositoryScriptProvidersV1} = await load(library,"🏃️process/🔌️providers/🟦️.ts");
issueRepositoryScriptProvidersV1(process.env);
const {createBuildBootstrapCapabilitiesV1} = await load(library, "🏗️build/📥️caller/📤️child/🟦️.ts");
const {readScriptPolicy, createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1} = await load(framework, "🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {stageVerifiedArtifactsV1} = await load(framework, "🏃️process/📦️artifacts/📤️publication/🟦️.ts");
const {repositoryLeaseDirectoryV1} = await load(library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
const {resolveMcpBin} = await load(library, "🚨️policy/🖥️cli/🟦️.ts");
const {installNativeRepoV1} = await load(moduleDir, "📥️installation/🟦️.ts");
const suffix = process.platform === "win32" ? ".exe" : "";
const files = new Map(["repo", "repo-build"].map(name => [name + suffix, join(pair, name + suffix)]));
const hashes = new Map(Array.from(files, ([name,path]) => [name,createHash("sha256").update(readFileSync(path)).digest("hex")]));
const capabilities = await createBuildBootstrapCapabilitiesV1(root, ["repo","run","repo-mcp:install"], process.env);
const policy = readScriptPolicy({version:1,owner:"repository:build",maximumElapsedMilliseconds:120000});
await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()), async invocation => {
    const control = createIssuedResourceControlV1(invocation,"repo:install",0);
    await stageVerifiedArtifactsV1(dirname(resolveMcpBin(root)), moduleDir + ":go:" + (process.env.SEMIO_BUILD_MODE ?? "prototype"), files, hashes,
        {leaseDirectory:repositoryLeaseDirectoryV1(root),control});
    await installNativeRepoV1({root:moduleDir,repoRoot:root,invocation,control});
});
