import { realpath } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = await realpath(process.cwd());
const at = (relative: string) => pathToFileURL(join(workspace, relative)).href;
const framework = "🧰️framework/🔨️modules/🏃️process";
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const library = repo + "/📚️library";
const launcher = join(workspace, repo, "🚀️launcher", "📦️packages", "🐹️go");
const [{ createBuildBootstrapCapabilitiesV1 }, { createScriptProcessEnvelope, withScriptProcessEnvelope }, { runCanonicalGoTests }] = await Promise.all([
  import(at(library + "/🏗️build/📥️caller/📤️child/🟦️.ts")),
  import(at(framework + "/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")),
  import(at(library + "/🧪️testing/🐹️go-plan/🟦️.ts")),
]);

const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", GOMAXPROCS: "2" };
const capabilities = await createBuildBootstrapCapabilitiesV1(workspace, ["repo", "run", "@semio-tech/repo-launcher-go:test"], env);
const policy = { version: 1, owner: "qualification:go-run-record", maximumElapsedMilliseconds: 120000 };
const envelope = createScriptProcessEnvelope(policy, capabilities, Date.now());
await withScriptProcessEnvelope(envelope, invocation => runCanonicalGoTests(launcher, [
  "-p", "1", "-count=1", "-v",
  "-run", process.argv[2] ?? "^Test(RunIDsEqualTheFixture|RunPolicyEqualsTheSchema|StartRunWritesTheCentralRecord|OnlyARealRunWithNoRunAroundIsRecorded|RunChildOutputLandsInTheLog)$",
], invocation, { env }));
