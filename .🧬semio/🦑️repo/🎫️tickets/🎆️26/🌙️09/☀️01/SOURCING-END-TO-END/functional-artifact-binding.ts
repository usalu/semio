import { strict as assert } from "node:assert";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";

const ids = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const panels: Record<string, string[]> = { "en-US": ["Pool", "Curated", "Preview", "Grid"], "de-DE": ["Pool", "Kuratiert", "Vorschau", "Raster"] };
function roster(rows: any) {
  assert.ok(Array.isArray(rows) && rows.length === ids.length);
  const sorted = rows.map(row => {
    assert.ok(row && typeof row.pluginId === "string" && /^[a-f0-9]{64}$/.test(row.artifactSha256));
    return { pluginId: row.pluginId, artifactSha256: row.artifactSha256 };
  }).sort((a, b) => a.pluginId.localeCompare(b.pluginId));
  assert.deepEqual(sorted.map(row => row.pluginId), ids);
  return sorted;
}
function validateBoundary(refresh: any, browser: any, live: any, baseline?: any) {
  assert.match(refresh.url, /^http:\/\/127\.0\.0\.1:[1-9][0-9]{3,4}\/$/);
  const port = new URL(refresh.url).port;
  assert.ok(Number(port) >= 1024 && Number(port) <= 65535);
  assert.equal(browser.url, refresh.url);
  assert.equal(live.url, refresh.url);
  assert.equal(live.owner, refresh.owner);
  assert.ok(typeof live.owner === "string" && live.owner.length > 0);
  assert.equal(live.pid, refresh.pid);
  assert.ok(Number.isSafeInteger(live.pid) && live.pid > 0 && Number.isSafeInteger(live.startedAtMs) && live.startedAtMs > 0);
  assert.ok(Array.isArray(browser.outcomes) && browser.outcomes.length === 2);
  assert.deepEqual(browser.outcomes.map((row: any) => row.locale).sort(), Object.keys(panels).sort());
  for (const row of browser.outcomes) { assert.equal(row.ready, true); assert.deepEqual(row.panels, panels[row.locale]); }
  const plugins = roster(live.plugins);
  assert.deepEqual(roster(browser.activated), plugins);
  const proof = { url: live.url, owner: live.owner, pid: live.pid, startedAtMs: live.startedAtMs, plugins };
  if (baseline !== undefined) assert.deepEqual(proof, baseline);
  return proof;
}

export function validateEvidence(refresh: any, browser: any, live: any, baseline?: any) {
  assert.equal(refresh.action, "refresh");
  assert.ok(Array.isArray(refresh.changed) && refresh.changed.includes("sourcing") && new Set(refresh.changed).size === refresh.changed.length && refresh.changed.every((id: string) => ids.includes(id)));
  return validateBoundary(refresh, browser, live, baseline);
}

export function validateLaunchEvidence(launch: any, browser: any, live: any, prior: any, expectedSource: string, baseline?: any) {
  assert.equal(launch.action, "launch");
  assert.equal(launch.startedAtMs, live.startedAtMs);
  assert.match(expectedSource, /^[a-f0-9]{64}$/);
  assert.equal(launch.sourceContentSha256, expectedSource);
  assert.ok(prior.pid !== live.pid && Number.isSafeInteger(prior.startedAtMs) && prior.startedAtMs > 0 && live.startedAtMs > prior.startedAtMs, "Launch requires a new process and later lease start");
  const previous = roster(prior.plugins);
  const current = roster(live.plugins);
  assert.notEqual(current.find(row => row.pluginId === "sourcing")!.artifactSha256, previous.find(row => row.pluginId === "sourcing")!.artifactSha256);
  const proof = { ...validateBoundary(launch, browser, live), sourceContentSha256: expectedSource };
  if (baseline !== undefined) assert.deepEqual(proof, baseline);
  return proof;
}

export function validateVerdicts(rows: unknown) {
  assert.ok(Array.isArray(rows) && rows.length > 0);
  const languages = new Set<string>();
  for (const row of rows) {
    assert.ok(row && typeof row === "object" && typeof row.step === "string" && row.pass === true);
    assert.ok(row.evidence && typeof row.evidence === "object" && !Array.isArray(row.evidence));
    const match = /^(en|de):\s*(\S.*)$/.exec(row.step);
    if (match) languages.add(match[1]!);
  }
  assert.deepEqual([...languages].sort(), ["de", "en"]);
}

async function main() {
  const [mode, baselinePath] = process.argv.slice(2);
  if (mode === "verdicts") {
    assert.ok(baselinePath);
    validateVerdicts(JSON.parse(await readFile(baselinePath, "utf8")));
    console.log("Journey verdicts verified");
    return;
  }
  assert.ok((mode === "init" || mode === "check") && baselinePath);
  const root = process.cwd(), generated = join(import.meta.dir, "🗑️generated");
  const isLaunch = process.env.SOURCING_ACTIVATION_ACTION === "launch";
  const browser = JSON.parse(await readFile(isLaunch ? process.env.SOURCING_BROWSER_RECEIPT! : join(generated, "sourcing-browser-after-descriptor-publication.json"), "utf8"));
  const lines = isLaunch ? [] : (await readFile(join(generated, "sourcing-activation-after-descriptor-publication.log"), "utf8")).trim().split(/\r?\n/);
  const refresh = isLaunch ? { url: browser.url } : JSON.parse(lines.at(-1)!);
  assert.equal(process.env.SOURCING_URL, refresh.url);
  const dev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
  const activation = join(dev, "♻️activation"), plugin = join(dev, "../🔌️plugin");
  const policy = JSON.parse(await readFile(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
  process.env.SEMIO_PLUGIN_CATALOG ??= join(root, policy.outputRoot);
  const { listServeInstancesV1, readServeInstanceLeaseV1, serveInstanceLayoutV1 } = await import(join(activation, "🪪️instance/🟦️.ts"));
  const { readActivationReceipt } = await import(join(activation, "🟦️.ts"));
  const { activationComponentDigestV1 } = await import(join(activation, "🔖️identity/🟦️.ts"));
  const { moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { runtimeCatalogBuildInventoryV1 } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
  const serving = listServeInstancesV1(root, "prototype").filter((row: any) => row.variant === "sourcing" && row.origin === new URL(refresh.url).origin && row.state === "serving");
  assert.equal(serving.length, 1);
  const lease = serving[0], layout = serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype");
  const receipt = readActivationReceipt(layout.activation);
  assert.equal(receipt.variant, "sourcing"); assert.equal(receipt.profile, "prototype");
  assert.deepEqual(receipt.plugins.map((row: any) => row.pluginId).sort(), ids);
  const directories = runtimeCatalogBuildInventoryV1().moduleDirectories, plugins = [];
  for (const row of receipt.plugins) {
    assert.ok(row.sourceContentSha256);
    const digest = await activationComponentDigestV1(join(layout.modules, moduleDirectoryName(row.pluginId, directories)), AbortSignal.timeout(60_000));
    assert.equal(digest, row.artifactSha256);
    plugins.push({ pluginId: row.pluginId, artifactSha256: digest });
  }
  const current = readServeInstanceLeaseV1(layout);
  assert.equal(current?.pid, lease.pid); assert.equal(current?.startedAtMs, lease.startedAtMs);
  assert.equal(current?.origin, lease.origin); assert.equal(current?.state, "serving");
  assert.deepEqual(readActivationReceipt(layout.activation), receipt);
  const baseline = mode === "check" ? JSON.parse(await readFile(baselinePath, "utf8")) : undefined;
  const live = { url: lease.origin + "/", owner: lease.owner, pid: lease.pid, startedAtMs: lease.startedAtMs, plugins };
  let proof;
  if (isLaunch) {
    const priorBrowser = JSON.parse(await readFile(process.env.SOURCING_PRIOR_BROWSER!, "utf8"));
    const prior = { owner: process.env.SOURCING_PRIOR_OWNER, pid: Number(process.env.SOURCING_PRIOR_PID), startedAtMs: Number(process.env.SOURCING_PRIOR_STARTED_AT_MS), plugins: priorBrowser.activated };
    assert.ok(prior.owner && Number.isSafeInteger(prior.pid) && prior.pid > 0 && Number.isSafeInteger(prior.startedAtMs) && prior.startedAtMs > 0);
    const ingress = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
    const sourceHash = createHash("sha256").update(await readFile(join(root, ingress))).digest("hex");
    const sourceProof = JSON.parse(await readFile(join(layout.modules, "🪵️sourcing", "🧾️sources.json"), "utf8"));
    const rows = sourceProof.rows.filter((row: unknown[]) => row[0] === ingress);
    assert.equal(rows.length, 1); assert.equal(rows[0][1], sourceHash);
    assert.equal(createHash("sha256").update(await readFile(join(root, ingress))).digest("hex"), sourceHash);
    assert.deepEqual(readServeInstanceLeaseV1(layout), current);
    assert.deepEqual(readActivationReceipt(layout.activation), receipt);
    proof = validateLaunchEvidence({ action: "launch", ...live, sourceContentSha256: rows[0][1] }, browser, live, prior, sourceHash, baseline);
  } else proof = validateEvidence(refresh, browser, live, baseline);
  if (mode === "init") await writeFile(baselinePath, JSON.stringify(proof) + "\n", { flag: "wx" });
  console.log("Artifact boundary verified");
}
if (import.meta.main) main().catch(() => { console.error("Artifact or journey verification failed"); process.exitCode = 1; });
