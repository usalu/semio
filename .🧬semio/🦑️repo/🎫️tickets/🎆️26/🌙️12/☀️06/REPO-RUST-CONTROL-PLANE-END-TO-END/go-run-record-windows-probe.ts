import { mkdir, open, realpath, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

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

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const output = join(generated, "launcher-win.test.exe");
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", GOMAXPROCS: "2", GOOS: "windows", GOARCH: "amd64", CGO_ENABLED: "0" };
const capabilities = await createBuildBootstrapCapabilitiesV1(workspace, ["repo", "run", "@semio-tech/repo-launcher-go:test"], env);
const policy = { version: 1, owner: "qualification:go-run-record", maximumElapsedMilliseconds: 120000 };
const envelope = createScriptProcessEnvelope(policy, capabilities, Date.now());
try {
  await withScriptProcessEnvelope(envelope, invocation => runCanonicalGoTests(launcher, [
    "-p", "1", "-c", "-o", output,
  ], invocation, { env, packages: ["."], budgetMs: 120000 }));
  const image = await open(output, "r");
  try {
    const header = Buffer.alloc(2);
    const { bytesRead } = await image.read(header, 0, header.length, 0);
    if (bytesRead !== 2 || header.toString("ascii") !== "MZ") throw new Error("Windows executable header missing");
  } finally {
    await image.close();
  }
  console.log("Windows Go launcher tests cross-compiled; no Windows test executed.");
} finally {
  await rm(output, { force: true });
}
