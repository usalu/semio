import { pathToFileURL } from "node:url";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { assert, chromium, join, root, url } from "./journey-kit.ts";

const action = process.env.SOURCING_ACTIVATION_ACTION ?? "probe";
assert.ok(action === "probe" || action === "refresh");
const origin = new URL(url).origin;
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]{3,4}$/u);

const dev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const host = join(dev, "../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost");
const activation = join(dev, "♻️activation");
const { listServeInstancesV1, readServeInstanceLeaseV1, serveInstanceLayoutV1 } = await import(join(activation, "🪪️instance/🟦️.ts"));
const { readActivationReceipt } = await import(join(activation, "🟦️.ts"));
const serving = listServeInstancesV1(root, "prototype").filter(row => row.variant === "sourcing" && row.origin === origin && row.state === "serving");
assert.equal(serving.length, 1);
const [lease] = serving;
const layout = serveInstanceLayoutV1(root, lease.owner, lease.variant, lease.profile);
const before = readActivationReceipt(layout.activation);
const expected = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
assert.deepEqual(before.plugins.map(row => row.pluginId).sort(), expected);

const moduleUrl = (path: string) => "/@fs/" + pathToFileURL(join(host, path)).pathname;
const clientUrl = moduleUrl("🚀️plugin-lifecycle/⏳️on-demand-activation/🛣️dev-component/🟦️.ts");
const identityUrl = moduleUrl("🔐️identity-binding/🟦️.ts");
const ingress = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
const ingressDigest = async () => createHash("sha256").update(await readFile(join(root, ingress))).digest("hex");
const expectedIngress = action === "refresh" ? await ingressDigest() : undefined;
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  assert.equal((await page.goto(origin, { waitUntil: "commit", timeout: 60_000 }))?.status(), 200);
  const supported = await page.evaluate(async ({ clientUrl, identityUrl, action }) => {
    const { requestDevComponentV1 } = await import(clientUrl);
    const { announcedPageStreams } = await import(identityUrl);
    const endpoint = announcedPageStreams();
    if (typeof requestDevComponentV1 !== "function" || typeof endpoint.open !== "function" || typeof endpoint.close !== "function") return false;
    if (action === "refresh") await requestDevComponentV1(endpoint, "sourcing", AbortSignal.timeout(7_200_000), () => {});
    return true;
  }, { clientUrl, identityUrl, action });
  assert.equal(supported, true);
} finally {
  await browser.close();
}

const live = readServeInstanceLeaseV1(layout);
assert.equal(live?.pid, lease.pid);
assert.equal(live?.origin, lease.origin);
assert.equal(live?.startedAtMs, lease.startedAtMs);
assert.equal(live?.state, "serving");
const after = readActivationReceipt(layout.activation);
assert.deepEqual(after.plugins.map(row => row.pluginId).sort(), expected);
if (action === "refresh") {
  const previous = before.plugins.find(row => row.pluginId === "sourcing");
  const current = after.plugins.find(row => row.pluginId === "sourcing");
  assert.notEqual(current?.artifactSha256, previous?.artifactSha256, "The active Sourcing artifact must change");
  const sourceProof = JSON.parse(await readFile(join(layout.modules, "🪵️sourcing", "🧾️sources.json"), "utf8"));
  const rows = sourceProof.rows.filter((row: unknown[]) => row[0] === ingress);
  assert.equal(rows.length, 1, "The active artifact must name the command ingress source");
  assert.equal(rows[0][1], expectedIngress, "The active artifact must attest the updated ingress source");
  assert.equal(await ingressDigest(), expectedIngress, "Command ingress source changed during this assertion");

}
console.log(JSON.stringify({ action, url: origin + "/", owner: lease.owner, pid: lease.pid, changed: after.plugins.filter(row => !before.plugins.some(old => old.pluginId === row.pluginId && old.artifactSha256 === row.artifactSha256)).map(row => row.pluginId) }));
