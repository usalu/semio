import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { browserSuiteIdentityV1 } from "./bim-browser-suite.mjs";
import { captureScopedBrowserSuiteV1 } from "./bim-scoped-browser-suite.ts";
import { publishScopedRouteCheckpointV1, scopedBimRouteProofV1, scopedRouteFilesV1, verifyScopedRouteCheckpointV1 } from "./bim-scoped-route-proof.ts";

const output = join(import.meta.dirname, "🗑️generated");
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

test("scoped route is a captured browser scenario and refuses an absent sealed candidate", async () => {
  const suite = await captureScopedBrowserSuiteV1({
    folder: output, sourceRoot: process.cwd(), supportRoot: import.meta.dirname, paths: scopedRouteFilesV1,
  });
  try {
    expect(suite.manifest.files.slice(-2).map(row => row.path)).toEqual([...scopedRouteFilesV1]);
    const entry = await import(pathToFileURL(join(suite.root, scopedRouteFilesV1[0])).href);
    expect(typeof entry.scopedBimRouteBrowserV1).toBe("function");
    expect(await suite.verify()).toBe(true);
  } finally { await suite.close(); }
  await expect(scopedBimRouteProofV1("1".repeat(64), "2".repeat(64), AbortSignal.timeout(10000)))
    .rejects.toThrow("requires an existing sealed candidate");
});

test("checkpoint rejects changed browser evidence, another shipped tree and a mismatched runtime", async () => {
  const root = await mkdtemp(join(output, "rp-"));
  const folder = join(root, "acceptance-route");
  const scenario = join(folder, "scoped-route");
  const read = async (path: string) => readFile(path).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  const put = async (path: string, value: unknown) => {
    const bytes = Buffer.from(JSON.stringify(value));
    await Bun.write(path, bytes);
    return sha(bytes);
  };
  try {
    await mkdir(scenario, { recursive: true });
    const input = { root, sourcePin: "1".repeat(64), candidatePin: "2".repeat(64), buildPin: "3".repeat(64), signal: AbortSignal.timeout(10000) };
    const tree = "/🔌️plugin-modules.1234567890abcdef/";
    const release = JSON.stringify({ trees: [tree] });
    const runtime = { sourceCut: "4".repeat(64), componentSha256: "5".repeat(64), releaseSha256: sha(release) };
    const standard = await browserSuiteIdentityV1();
    const extra = await Promise.all(scopedRouteFilesV1.map(async path => {
      const bytes = await Bun.file(join(import.meta.dirname, path)).bytes();
      return { path, size: bytes.length, sha256: sha(bytes) };
    }));
    const files = [...standard.manifest.files, ...extra];
    const scopeInputsSha256 = await put(join(folder, "pages-browser-suite.json"), { version: 1, files });
    await put(join(folder, "candidate.json"), { receiptSha256: input.candidatePin, release });
    const browserPath = join(scenario, "scoped-route-result.json");
    const path = join(folder, "scoped-route-scoped-proof.json");
    const make = async (pluginTree: string) => {
      const packageRoute = pluginTree + "🏬️bim/";
      const results = { packageRoute, mounted: true, requests: [
        { path: "/bim-route-check" + packageRoute + "🔣️.json", status: 200, destination: "" },
        { path: "/bim-route-check" + packageRoute + "🌉️bridge.js", status: 200, destination: "script" },
      ] };
      const browserResultSha256 = await put(browserPath, { component: runtime.componentSha256, results });
      const { sourcePin, candidatePin, buildPin } = input;
      return { path, pin: await put(path, { schema: "bim-scoped-route-scoped-proof/v1", sourcePin, candidatePin, buildPin,
        ...runtime, scopeInputsSha256, browserResultSha256, inputs: files, results }) };
    };
    await expect(publishScopedRouteCheckpointV1(input, runtime, await make("/🔌️plugin-modules.1234567890abcdee/"), read))
      .rejects.toThrow("different plugin tree");
    const proof = await make(tree);
    const checkpoint = await publishScopedRouteCheckpointV1(input, runtime, proof, read);
    expect(await verifyScopedRouteCheckpointV1(input, read, { expectedRuntime: runtime })).toEqual(checkpoint);
    await expect(verifyScopedRouteCheckpointV1(input, read, { expectedRuntime: { ...runtime, sourceCut: "6".repeat(64) } })).rejects.toThrow("Missing scoped route checkpoint");
    await put(browserPath, { component: runtime.componentSha256, results: null });
    await expect(verifyScopedRouteCheckpointV1(input, read, { expectedRuntime: runtime })).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});
