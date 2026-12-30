import { test, expect, mock } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { existsSync } from "node:fs";
const root = process.cwd(), generated = join(import.meta.dir, "🗑️generated");
let behavior = "ok", events: string[] = [], scratch = "", controller = new AbortController();
const original = { buildMode: "release" }, invocation = { capabilities: original }, token = {};
mock.module("@semio-tech/repo-lib/artifacts", () => ({
  readNativeCallerAuthorityV1: () => ({ original, sourceRoot: root }), sameCallerCheckoutV1: () => true,
  withArtifactDestinationTaskV1: async (actual: unknown, owner: unknown, run: Function) => { if (actual !== token || owner !== invocation) throw Error("foreign scratch"); events.push("scratch-open"); try { return await run({ workspace: root, mode: "release", directory: scratch, control: { signal: controller.signal } }); } finally { events.push("scratch-close"); } },
}));
mock.module("@semio-tech/repo-lib/dev", () => ({ withViteArtifactV1: async (_root: unknown, mode: unknown, owner: unknown, _invocation: unknown, _control: unknown, run: Function) => {
  events.push("reader-open"); if (mode !== "release" || owner !== "os-dev:local-bundle:remodel:react" || behavior === "foreign" || behavior === "missing") throw Error("receipt refused");
  const artifact = { path: "/held", owner: "fixture:held", files: ["index.html", "asset.js"], control: { signal: controller.signal }, recheck: async () => { events.push("recheck"); if (behavior === "corrupt") throw Error("artifact changed"); } };
  const result = await run(artifact); events.push("reader-settled"); return result;
} }));
const contribution = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts");
mock.module(contribution, () => ({ loadDevContribution: () => ({ site: "site.json", ownerRoot: "owned" }), resolveDevContributionFile: (_workspace: string, path: string) => path === "owned/schema" ? join(scratch, "schema.json") : path === "site.json" ? join(scratch, "site.json") : join(root, path) }));
const publication = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
mock.module(publication, () => ({ SITE_MANIFEST: ".semio-site.json", publishSiteV1: async (options: any) => { events.push("publish"); if (behavior === "source-change") await writeFile(join(scratch, "icon.svg"), "changed"); expect(options.sourceFiles).toEqual(["index.html", "asset.js"]); expect(options.sourceArtifactOwner).toBe("fixture:held"); if (behavior === "cancel") { controller.abort(); options.signal.throwIfAborted(); } await writeFile(join(options.destination, ".semio-site.json"), "{}"); }, readSitePromotionCandidateV1: async (path: string, digest: string) => { events.push("verify"); if (behavior === "candidate-tamper" && events.includes("consume")) throw Error("candidate changed"); expect(createHash("sha256").update(await readFile(join(path, ".semio-site.json"))).digest("hex")).toBe(digest); return { receiptSha256: digest, files: [{ path: "index.html", bytes: 1, sha256: "a".repeat(64) }] }; } }));
const { withLocalBundleSiteCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts");
for (const scenario of ["ok", "missing", "foreign", "corrupt", "cancel", "candidate-tamper", "consumer-fault", "source-change", "source-change-after"]) test(`held candidate ${scenario}`, async () => {
  behavior = scenario; events = []; controller = new AbortController(); await mkdir(generated, { recursive: true }); scratch = await mkdtemp(join(generated, "candidate-law-"));
  try { await writeFile(join(scratch, "site.json"), JSON.stringify({ staticLocalStorage: true, icon: "icon.svg", editors: [{variant:"remodel", picture:"picture.svg"}] })); await writeFile(join(scratch, "schema.json"), "{}"); await writeFile(join(scratch, "icon.svg"), "icon"); await writeFile(join(scratch, "picture.svg"), "picture");
    const run = () => withLocalBundleSiteCandidateV1({ workspace: root, variant: "remodel", contribution: "owned/schema", invocation: invocation as never, scratch: token as never }, async (candidate) => { events.push("consume"); if (behavior === "source-change-after") await writeFile(join(scratch, "picture.svg"), "changed"); if (behavior === "consumer-fault") throw Error("consumer failed"); expect(candidate.files.map((file: {path:string}) => file.path)).toEqual(["index.html", ".semio-site.json"]); expect(candidate.files[1].sha256).toBe(candidate.receiptSha256); return 42; });
    if (scenario === "ok") { expect(await run()).toBe(42); expect(events).toEqual(["scratch-open", "reader-open", "publish", "recheck", "reader-settled", "verify", "consume", "verify", "scratch-close"]); }
    else { await expect(run()).rejects.toThrow(); if (scenario !== "candidate-tamper" && scenario !== "consumer-fault" && scenario !== "source-change-after") expect(events).not.toContain("consume"); expect(events.at(-1)).toBe("scratch-close"); }
    expect(existsSync(join(scratch, "candidate"))).toBe(false);
  } finally { await rm(scratch, { recursive: true, force: true }); }
});
