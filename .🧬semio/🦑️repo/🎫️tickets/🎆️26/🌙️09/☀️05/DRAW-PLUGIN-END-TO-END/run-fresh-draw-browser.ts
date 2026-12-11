/** 🚦️ Verifies a fresh local and hosted Draw component before and after a browser workload. */
import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { lstat, writeFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [origin, stagedDirectory, component, locale, attempt, scenario = "vector-workloads", variant] = Bun.argv.slice(2);
assert(origin && stagedDirectory && /^[a-f0-9]{64}$/u.test(component ?? "") && ["en", "de"].includes(locale ?? "") && /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(attempt ?? ""));
assert(["vector-workloads", "productive-edits", "mixed-intake", "startup", "group-persistence", "appearance-persistence", "staged-identity", "productive-suite", "viewer-raster", "viewer-raster-suite", "viewer-large-raster", "viewer-io-full", "viewer-layers-pdf", "viewer-mixed-svg", "draw-locale-smoke", "draw-end-to-end", "persistence-recheck", "ingress-export-diagnostics", "mounted-diagnostics"].includes(scenario));
if (variant) assert(scenario === "productive-edits" ? /^(48|192|768)$/u.test(variant) : scenario === "mixed-intake" && /^mixed-(first|repeat|window|attached|attached-export|attached-reload)$/u.test(variant));
const base = new URL(origin);
assert(base.protocol === "http:" && base.hostname === "127.0.0.1" && /^[0-9]+$/u.test(base.port));
const directory = resolve(stagedDirectory), generated = join(import.meta.dir, "🗑️generated", "performance-dec10");
const bundle = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const inventory = join(bundle, "📦️distribution/📋️inventory/🟦️.ts");
const { restoreDevArtifactStream } = await import("./restore-dev-artifact-stream.mjs");
await restoreDevArtifactStream(inventory);
const { artifactFiles } = await import(inventory);
const { verifyBrowserReceiptV1 } = await import(join(bundle, "🏗️materialization/🧾️browser-receipt/🟦️.ts"));
const names = ["semio_hub_draw_component.core.wasm", "semio_hub_draw_component.core2.wasm", "semio_hub_draw_component.core3.wasm"];
const stamp = async (path: string) => { const s = await lstat(path, { bigint: true }); assert(s.isFile() && !s.isSymbolicLink()); return [s.dev, s.ino, s.size, s.mtimeNs, s.ctimeNs].join(":"); };
const digest = async (stream: AsyncIterable<Uint8Array>) => { const hash = new Bun.CryptoHasher("sha256"); let bytes = 0; for await (const chunk of stream) { bytes += chunk.byteLength; hash.update(chunk); } return { bytes, sha256: hash.digest("hex") }; };
const local = async (name: string) => { const path = join(directory, name), before = await stamp(path), result = await digest(createReadStream(path)); assert.equal(await stamp(path), before, `Staged file changed: ${name}`); return result; };
const receiptPath = join(directory, "🧾️receipt.json"), receiptStamp = await stamp(receiptPath);
const receipt = await Bun.file(receiptPath).json() as { pluginId?: string; profile?: string; wasmSha256?: string; wasmBytes?: number; semanticDescriptorSha256?: string; sourceTreeDigest: string; provenanceSha256: string };
assert.equal(receipt.pluginId, "draw"); assert.equal(receipt.profile, "prototype"); assert.equal(receipt.wasmSha256, component);
assert(Number.isSafeInteger(receipt.wasmBytes) && receipt.wasmBytes! > 0);
const receiptFile = await local("🧾️receipt.json");
const transpilePath = join(directory, "🧾️transpile.json"), transpileStamp = await stamp(transpilePath);
const transpile = await Bun.file(transpilePath).json() as { componentReceiptSha256?: string; rawComponentSha256?: string; transpile?: { files?: { path: string; bytes: number; sha256: string }[] } };
assert.equal(transpile.componentReceiptSha256, receiptFile.sha256);
assert.equal(transpile.rawComponentSha256, component);
const cores = await Promise.all(names.map(async name => ({ name, ...await local(name) })));
for (const core of cores) {
  const rows = transpile.transpile?.files?.filter(row => row.path === core.name) ?? [];
  assert.equal(rows.length, 1, `Unique staged core receipt required: ${core.name}`);
  assert.deepEqual({ bytes: rows[0]!.bytes, sha256: rows[0]!.sha256 }, { bytes: core.bytes, sha256: core.sha256 });
}
assert.equal(await stamp(receiptPath), receiptStamp, "Staged receipt changed");
assert.equal(await stamp(transpilePath), transpileStamp, "Staged transpile receipt changed");
const browserReceiptPath = join(dirname(directory), ".r", basename(directory), "receipt.json");
const browserStamp = await stamp(browserReceiptPath);
const browserReceipt = await Bun.file(browserReceiptPath).json();
const roster = artifactFiles(directory);
roster.delete(".semio-artifact.json");
const browserIdentity = {
  sourceCutDigest: browserReceipt.identity.sourceCutDigest,
  sourceTreeDigest: receipt.sourceTreeDigest,
  provenanceSha256: receipt.provenanceSha256,
  owner: "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser",
  plugin: "draw",
  package: "semio-hub-draw-component",
  profile: "prototype" as const,
};
assert(await verifyBrowserReceiptV1(roster, browserReceipt, browserIdentity, AbortSignal.timeout(60000)), "Staged browser artifact differs from its owned receipt");
assert.equal(await stamp(browserReceiptPath), browserStamp, "Browser publication receipt changed");
assert.equal(await stamp(receiptPath), receiptStamp, "Staged component receipt changed");
assert.equal(await stamp(transpilePath), transpileStamp, "Staged transpile receipt changed");
const identity = { component, componentBytes: receipt.wasmBytes, receipt, receiptSha256: receiptFile.sha256, browserIdentity, browserFiles: roster.size, cores };
const publicationPath = join(generated, `fresh-publication-${attempt}.json`);
await writeFile(publicationPath, JSON.stringify(identity, null, 2));
if (scenario === "staged-identity") { console.log(JSON.stringify({component, cores})); process.exit(0); }
const url = (file: string) => new URL(["🔌️plugin-modules", "🖍️draw", file].map(encodeURIComponent).join("/"), base);
const verify = async () => {
  const response = await fetch(url("🧾️receipt.json"), { signal: AbortSignal.timeout(5000), cache: "no-store" });
  assert(response.ok); const receiptBytes = new Uint8Array(await response.arrayBuffer());
  assert.equal(new Bun.CryptoHasher("sha256").update(receiptBytes).digest("hex"), receiptFile.sha256, "Hosted receipt differs");
  const hosted = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(receiptBytes)) as { wasmSha256?: string; wasmBytes?: number; profile?: string; pluginId?: string };
  assert.deepEqual([hosted.pluginId, hosted.profile, hosted.wasmSha256, hosted.wasmBytes], ["draw", "prototype", component, receipt.wasmBytes]);
  for (const core of cores) {
    const response = await fetch(url(core.name), { signal: AbortSignal.timeout(120000), cache: "no-store" });
    assert(response.ok && response.body, `Missing hosted core ${core.name}`);
    assert.deepEqual(await digest(response.body), { bytes: core.bytes, sha256: core.sha256 }, `Hosted core differs: ${core.name}`);
  }
};
const env = { ...process.env, S_OS_PORT: base.port, DRAW_NATIVE_BUILD_MODE: "prototype", DRAW_FIX_PACKAGE_TRAVERSAL: "1", SEMIO_DEV_STALE_COMPONENT_POLICY: "refuse",
  ...(process.env.DRAW_FRESH_RUNTIME_DIAGNOSTICS === "1" ? { VITE_SEMIO_RUNTIME_DIAGNOSTICS: "1" } : {}),
};
const light = ["repo", "tools", "exec", "--light", "bun", "--"];
const spawn = (args: string[], overrides: Record<string, string> = {}) => Bun.spawn([...light, ...args], { env: { ...env, ...overrides }, stdout: "inherit", stderr: "inherit", stdin: "ignore" });
const host = process.env.DRAW_FRESH_EXISTING_HOST === "1" ? undefined : spawn([join(import.meta.dir, "draw-native-dev.ts"), generated, `serve-fresh-${attempt}`, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts", "serve", "draw", "react", "prototype"]);
let workload: ReturnType<typeof spawn> | undefined;
let stopped = false;
const stop = () => { stopped = true; workload?.kill("SIGTERM"); host?.kill("SIGTERM"); };
process.once("SIGINT", stop); process.once("SIGTERM", stop);
try {
  const deadline = Date.now() + 300000;
  for (;;) {
    const response = await fetch(url("🧾️receipt.json"), { signal: AbortSignal.timeout(3000), cache: "no-store" }).catch(() => undefined);
    if (response?.ok) break;
    if (host && host.exitCode !== null) throw Error(`Fresh host exited: ${host.exitCode}`);
    if (Date.now() >= deadline) throw Error("Fresh host receipt deadline exceeded");
    await delay(500);
  }
  await verify();
  const scripts = { "mixed-intake": "probe-repeat-svg-import.ts", "startup": "probe-startup-phases.ts", "group-persistence": "group-persistence-browser.mjs", "appearance-persistence": "appearance-folder.mjs", "viewer-raster": "journey-io-viewer-28.mjs" } as const;
  const productive = [
    {scenario:"vector-workloads",variant:undefined,suffix:"base"},
    {scenario:"mixed-intake",variant:"mixed-attached-export",suffix:"repeat"},
    {scenario:"mixed-intake",variant:"mixed-attached-reload",suffix:"reload"},
    {scenario:"group-persistence",variant:undefined,suffix:"group"},
    {scenario:"appearance-persistence",variant:undefined,suffix:"paint"},
    {scenario:"viewer-raster",variant:undefined,suffix:"raster"},
    {scenario:"productive-edits",variant:"192",suffix:"edit192"},
    {scenario:"productive-edits",variant:"768",suffix:"edit768"},
    {scenario:"startup",variant:undefined,suffix:"boot"},
  ];
  const layerScroll = {scenario:"mixed-intake",variant:"mixed-window",suffix:"layers"};
  const largeRasters = ["png", "jpeg"].map(suffix => ({scenario:"viewer-raster",variant:undefined,suffix}));
  const viewerAcceptance = {scenario:"viewer-raster",variant:"acceptance",suffix:"viewer"};
  const suites = new Map([
    ["draw-end-to-end", [...largeRasters, layerScroll, ...productive, viewerAcceptance]],
    ["productive-suite", productive],
    ["viewer-large-raster", largeRasters],
    ["viewer-mixed-svg", [{scenario:"viewer-raster",variant:undefined,suffix:"raster"}]],
    ["draw-locale-smoke", [...productive.filter(task => ["group", "raster", "boot"].includes(task.suffix)), viewerAcceptance]],
  ]);
  const planned = suites.get(scenario) ?? (scenario === "persistence-recheck"
      ? [
        {scenario:"mixed-intake",variant:"mixed-attached-reload",suffix:"reload"},
        {scenario:"appearance-persistence",variant:undefined,suffix:"paint"},
        {scenario:"viewer-raster",variant:undefined,suffix:"raster"},
        {scenario:"viewer-raster",variant:undefined,suffix:"rasterdiag"},
        {scenario:"productive-edits",variant:"768",suffix:"pdfdiag"},
      ]
      : scenario === "ingress-export-diagnostics"
        ? [
          {scenario:"viewer-raster",variant:undefined,suffix:"rasterdiag"},
          {scenario:"productive-edits",variant:"768",suffix:"pdfdiag"},
        ]
        : scenario === "mounted-diagnostics"
          ? [
            {scenario:"viewer-raster",variant:undefined,suffix:"rasterdiag"},
            {scenario:"mixed-intake",variant:"mixed-first",suffix:"panel"},
            {scenario:"productive-edits",variant:"768",suffix:"selection"},
            {scenario:"productive-edits",variant:"768",suffix:"pdfdiag"},
          ]
          : scenario === "viewer-raster-suite"
            ? ["blank", "demo"].map(suffix => ({scenario:"viewer-raster",variant:undefined,suffix}))
            : scenario === "viewer-layers-pdf"
              ? [
                {scenario:"viewer-raster",variant:undefined,suffix:"blank"},
                layerScroll,
                {scenario:"productive-edits",variant:"768",suffix:"edit768"},
              ]
              : [{scenario,variant,suffix:""}]);
  if (scenario === "viewer-io-full") planned.splice(0, planned.length, {scenario:"viewer-raster",variant:undefined,suffix:""});
  const outcomes = [];
  for (const task of planned) {
    if (stopped) throw Error("Draw browser verification cancelled");
    if (scenario === "persistence-recheck" && task.suffix === "rasterdiag" && !outcomes.some(outcome => outcome.name === attempt+"-raster" && outcome.status !== 0)) continue;
    const name = task.suffix ? attempt + "-" + task.suffix : attempt;
    const script = task.scenario in scripts ? scripts[task.scenario as keyof typeof scripts] : "run-draw-workload.ts";
    const run = join(import.meta.dir, script);
    let args: string[];
    if (task.scenario === "startup") {
      args = [origin, locale, "fresh-"+name, url(names[0]!).href, publicationPath, "repeat"];
    } else if (task.scenario === "mixed-intake") {
      args = [origin, locale, "matrix-"+name];
    } else if (task.scenario === "viewer-raster") {
      args = [origin, locale, join(generated, "fresh-"+name+"-"+locale)];
    } else if (task.scenario === "group-persistence" || task.scenario === "appearance-persistence") {
      args = ["--serve", origin, "--locale", locale, "--output", join(generated, "fresh-"+name+"-"+locale)];
      if (task.scenario === "group-persistence") {
        args.push("--artifact", component);
      } else {
        assert(receipt.semanticDescriptorSha256 && /^[a-f0-9]{64}$/u.test(receipt.semanticDescriptorSha256), "Fresh semantic descriptor identity required");
        args.push("--component-sha", component, "--semantic-sha", receipt.semanticDescriptorSha256);
      }
    } else {
      args = [origin, component, "fresh-"+name, locale, task.scenario];
    }
    const overrides: Record<string, string> = {};
    if (task.scenario === "viewer-raster" && scenario !== "viewer-io-full") overrides.IO28_ONLY = "viewer-imported-raster";
    if (task === viewerAcceptance) overrides.IO28_ONLY = "import-foreign-files-refused-without-crash,viewer-enter,viewer-camera,viewer-host-only,viewer-readonly,viewer-actions,viewer-example,editor-restored";
    if (["draw-end-to-end", "viewer-mixed-svg"].includes(scenario) && task.suffix === "raster") {
      overrides.IO28_RASTER_START = "demo";
      overrides.IO28_MIXED_SVG = "1";
      if (scenario === "viewer-mixed-svg") overrides.DRAW_REQUIRE_SVG11_XLINK = "1";
    }
    if (task.scenario === "viewer-raster" && ["viewer-raster-suite", "viewer-layers-pdf"].includes(scenario)) {
      overrides.IO28_RASTER_START = task.suffix;
      overrides.IO28_RASTER_SCREENSHOT_ORACLE = "1";
    }
    if (largeRasters.some(raster => raster === task)) {
      overrides.IO28_RASTER_START = "blank";
      overrides.IO28_RASTER_SCREENSHOT_ORACLE = "1";
      overrides.IO28_LARGE_RASTER_FORMAT = task.suffix;
    }
    if (task.suffix === "pdfdiag") overrides.DRAW_FRESH_RUNTIME_DIAGNOSTICS = "1";
    if (task.suffix === "rasterdiag") overrides.IO28_RASTER_INGRESS_DIAGNOSTICS = "1";
    if (scenario === "mounted-diagnostics" && task.suffix === "selection") overrides.DRAW_EDIT_SELECTION_DIAGNOSTICS = "1";
    if (scenario === "mounted-diagnostics" && task.suffix === "pdfdiag") overrides.DRAW_EDIT_EXPORT_ONLY = "1";
    workload = spawn([run, ...args, ...(task.variant ? [task.variant] : [])], overrides);
    const status = await workload.exited;
    outcomes.push({ scenario:task.scenario, variant:task.variant, name, status });
    console.log("Draw browser workload", name, status);
    if (host && host.exitCode !== null) throw Error("Draw host exited between workloads");
  }
  await verify();
  const status = outcomes.find(outcome=>outcome.status!==0)?.status ?? 0;
  await writeFile(join(generated, "fresh-report-"+attempt+".json"), JSON.stringify({ ...identity, origin, locale, scenario, variant, status, outcomes, verifiedBeforeAndAfter: true }, null, 2));
  if (status !== 0) throw Error("Draw browser workload failed: "+status);
} finally {
  if (host?.exitCode === null) host.kill("SIGTERM");
  await host?.exited;
  process.off("SIGINT", stop); process.off("SIGTERM", stop);
}
