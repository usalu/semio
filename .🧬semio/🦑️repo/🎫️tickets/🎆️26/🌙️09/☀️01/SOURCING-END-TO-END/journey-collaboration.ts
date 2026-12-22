import { createHash } from "node:crypto";
import { coreReceipt } from "./journey-core-receipt.ts";
import { verifyMountedExtensions } from "./hub-extension-receipt.ts";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import type { Response } from "playwright";
import { trustedPluginModuleSourceOfEntryV1 } from "@semio-tech/framework/plugin-module";
import { decodeTrustedPluginModuleBundleV1, validateTrustedPluginModuleIndexV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts";
import { HUB_PLUGIN_MODULE_ROUTE, HUB_SAME_ORIGIN_MOUNT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts";
import { storedPluginModuleUrlV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🗄️store/🟦️.ts";
import { assert, awaitBeacon, dismissIntroduction, join, out, root, runJourneys, session, stockNames, url, verdicts, writeFile, type Browser, type Locator } from "./journey-kit.ts";

/** 👥️ Sourcing curation collaboration journey (6081): the presence roster of a lone session (role, localized label and empty text), two browser contexts of one host staying isolated, and the curated state the `catalog:out` port exports (kinds and counts of `🔌️catalog-out/🔣️.json`, asserted by the Rust port tests) typed through the UI; English and German.
 * The native dev host runs `S_LOCAL_ONLY=1` without a hub, and a hub is the only transport of presence between sessions (`PresenceBar` roster, interaction marks of the broadcast `rows` domain), so peers appear only on a hub-linked host; no hub binary is built here (see `📓️presence-catalog-port-2026-11-28.md`).
 * Hub steps: with `SOURCING_HUB_SERVE_URL` (the hub-linked official sourcing serve, never 6081) and `SOURCING_RELAY_CONTROL` (the link relay control URL) `hubSteps` runs two different hub users on one shared curation document. Without them these steps are not run and not reported as passed.
 * Usage: `JOURNEY=collaboration bun journey-collaboration.ts [en|de ...]` with the native sourcing host on 6081; `SOURCING_HUB_SERVE_URL=http://127.0.0.1:6084/ SOURCING_RELAY_CONTROL=http://127.0.0.1:8791 ...` adds the hub steps (see `presence-live.sh`).
 * @see ./journey-kit.ts
 * @see ./presence-catalog-port-2026-11-28.md */

const fixtureRoot = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures";
const fixture = (name: string) => JSON.parse(readFileSync(join(root, fixtureRoot, name), "utf8"));
const oracle = fixture("🔌️catalog-out/🔣️.json") as { curated: { objectId: string; count: number }[]; expected: { objectKindIds: string[]; curated: { id: string; count: number }[]; totalCount: number } };
const stockIds = (fixture("📦️expected-stock.json") as { id: string }[]).map(kind => kind.id);
const hubServe = process.env.SOURCING_HUB_SERVE_URL;
const hubOnly = process.env.SOURCING_HUB_ONLY === "1";
const relayControl = process.env.SOURCING_RELAY_CONTROL;
if (hubOnly && (!hubServe || !relayControl)) throw new Error("hub-only collaboration requires the hub serve and relay control URLs");
const peerLabel = { en: (name: string) => `${name}'s selection`, de: (name: string) => `Auswahl von ${name}` } as const;
const harness = hubServe === undefined ? undefined : await import(pathToFileURL(join(root, "🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts")).href);
const humans = harness === undefined ? [] : [
  { email: harness.COLLAB_E2E_USER1_EMAIL as string, password: harness.COLLAB_E2E_USER1_PASSWORD as string, display: harness.COLLAB_E2E_USER1_DISPLAY as string },
  { email: harness.COLLAB_E2E_USER2_EMAIL as string, password: harness.COLLAB_E2E_USER2_PASSWORD as string, display: harness.COLLAB_E2E_USER2_DISPLAY as string },
];
const roster = { en: { label: "People here", empty: "No one else is here" }, de: { label: "Anwesende", empty: "Niemand sonst ist hier" } } as const;

type Seat = Awaited<ReturnType<typeof session>>;
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** 🧾️ Reads the live publication and records the exact entry served by each browser's installed module store. */
async function trustedSourcing(serve: string) {
  const indexUrl = new URL(HUB_SAME_ORIGIN_MOUNT + HUB_PLUGIN_MODULE_ROUTE, serve);
  const indexResponse = await fetch(indexUrl, { signal: AbortSignal.timeout(30_000) });
  assert.equal(indexResponse.status, 200);
  const index = validateTrustedPluginModuleIndexV1(await indexResponse.json());
  const entry = index.modules.find(module => module.pluginId === "sourcing");
  assert.ok(entry, "the current Hub generation must publish sourcing");
  const manifestResponse = await fetch(`${indexUrl.href}/${entry.bundleSha256}`, { signal: AbortSignal.timeout(30_000) });
  assert.equal(manifestResponse.status, 200);
  const bytes = new Uint8Array(await manifestResponse.arrayBuffer());
  assert.equal(bytes.byteLength, entry.bundleByteLength);
  assert.equal(sha256(bytes), entry.bundleSha256);
  const manifest = decodeTrustedPluginModuleBundleV1(bytes, trustedPluginModuleSourceOfEntryV1(entry));
  assert.equal(manifest.entry, entry.entry);
  const bridge = manifest.files.find(file => file.path === entry.entry);
  assert.ok(bridge);
  const storedUrl = (path: string) => new URL(storedPluginModuleUrlV1(index.generationId, entry.bundleSha256, path), serve).href;
  const moduleUrl = storedUrl(entry.entry);
  const cores = new Map(manifest.files.filter(file => /\.wasm(?:\.gz\.bin)?$/u.test(file.path)).map(file => [storedUrl(file.path), file]));
  assert.ok(cores.size > 0, "the published sourcing bundle must contain browser Wasm");
  return {
    generationId: index.generationId,
    entry,
    moduleUrl,
    async extensions(seat: Seat) {
      const get = async (suffix: string, maximum: number) => {
        const response = await seat.context.request.get(indexUrl.href + suffix, { timeout: 30_000, maxRedirects: 0 });
        assert.equal(response.status(), 200);
        const bytes = await response.body();
        assert.ok(bytes.byteLength <= maximum);
        return bytes;
      };
      const current = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await get("", 4 * 1024 * 1024)));
      const claims = await verifyMountedExtensions(current, index.generationId, get);
      const after = validateTrustedPluginModuleIndexV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await get("", 4 * 1024 * 1024))));
      assert.deepEqual(after, validateTrustedPluginModuleIndexV1(current));
      return claims;
    },
    observe(seat: Seat) {
      let witnessed: Promise<string> | undefined;
      const observedCores = new Map<string, Promise<{ path: string; bytes: number; sha256: string }>>();
      const capture = (response: Response) => {
        if (response.status() !== 200 || !response.fromServiceWorker()) return;
        if (response.url() === moduleUrl && witnessed === undefined) {
          witnessed = response.body().then(sha256);
          void witnessed.catch(() => undefined);
        }
        const core = cores.get(response.url());
        if (core !== undefined) {
          const receipt = coreReceipt(response.body(), Number(response.headers()["content-length"]), core);
          void receipt.catch(() => undefined);
          observedCores.set(core.path, receipt);
        }
      };
      seat.context.on("response", capture);
      return async () => {
        try {
          await seat.eventually(async () => {
            assert.ok(witnessed, `no stored sourcing bridge response from ${moduleUrl}`);
            assert.ok(observedCores.size > 0, "no stored sourcing Wasm response");
          }, 30_000);
          assert.ok(witnessed);
          assert.equal(await witnessed, bridge.sha256);
          const coreResponses = await Promise.all(observedCores.values());
          return { bridgeSha256: bridge.sha256, coreResponses };
        } finally {
          seat.context.off("response", capture);
        }
      };
    },
  };
}
const dialogOf = (page: Seat["page"]) => page.locator('[role="dialog"][data-slot="dialog-content"]');
const nodeKey = (page: Seat["page"], key: string) => page.locator(`[data-ui-node-key="${key}"]`).first();
const activate = async (page: Seat["page"], key: string) => { const node = nodeKey(page, key); await node.waitFor({ state: "attached", timeout: 60_000 }); await node.focus(); await node.press("Enter"); };
const pick = async (page: Seat["page"], trigger: string, option: RegExp) => { await page.locator(`[id="${trigger}"]`).click(); await page.getByRole("option", { name: option }).first().click(); await page.waitForTimeout(200); };
const submit = async (page: Seat["page"]) => { await page.locator('[id="ui.dialog.submit"]').click(); await dialogOf(page).waitFor({ state: "hidden", timeout: 30_000 }); };
const keyIds = (page: Seat["page"], prefix: string) => page.locator(`[data-ui-node-key^="${prefix}:"]`).evaluateAll(nodes => nodes.map(node => ({ key: node.getAttribute("data-ui-node-key") ?? "", text: node.textContent ?? "" })));
const namedRow = async (page: Seat["page"], prefix: string, name: string, timeout = 90_000) => {
  const deadline = Date.now() + timeout;
  for (;;) {
    const hit = (await keyIds(page, prefix)).find(row => row.text.includes(name));
    if (hit) return hit.key.slice(prefix.length + 1);
    const scrollers = page.locator('[data-slot="table-window-scroll"]');
    for (let index = 0, count = await scrollers.count(); index < count; index += 1) {
      const scroller = scrollers.nth(index);
      for (let top = 0; ; ) {
        const metrics = await scroller.evaluate((element, y) => { element.scrollTop = y; return { top: element.scrollTop, height: element.scrollHeight, client: element.clientHeight }; }, top);
        await page.waitForTimeout(400);
        const found = (await keyIds(page, prefix)).find(row => row.text.includes(name));
        if (found) return found.key.slice(prefix.length + 1);
        if (metrics.top + metrics.client >= metrics.height || Date.now() > deadline) break;
        top = metrics.top + Math.max(1, Math.floor(metrics.client * 0.8));
      }
    }
    if (Date.now() > deadline) throw new Error(`no ${prefix} row named ${name}`);
    await page.waitForTimeout(500);
  }
};
const rowAction = async (page: Seat["page"], prefix: string, id: string, pattern: RegExp) => {
  const buttons = page.locator(`[data-ui-node-key="${prefix}:${id}"] button`);
  for (let index = 0, count = await buttons.count(); index < count; index += 1) {
    const button = buttons.nth(index);
    const label = `${(await button.getAttribute("aria-label")) ?? ""} ${(await button.getAttribute("title")) ?? ""} ${(await button.textContent()) ?? ""}`;
    if (pattern.test(label)) { await button.focus(); await button.press("Enter"); return; }
  }
  throw new Error(`row ${prefix}:${id} has no action ${pattern}`);
};
const signIn = async (page: Seat["page"], email: string, password: string) => {
  await page.locator('[data-semio-hub-sign-in=""]').first().click();
  const form = page.locator("[data-semio-hub-workspace]");
  await form.waitFor({ state: "visible", timeout: 30_000 });
  await form.locator('input[type="email"]').fill(email);
  await form.locator('input[type="password"]').fill(password);
  await form.locator('[id="os.hub.signIn.submit"]').click();
  await page.waitForFunction(() => !document.querySelector('[data-semio-hub-sign-in=""]'), undefined, { timeout: 60_000 });
  await page.locator('[data-semio-hub-workspace] [id="os.hub.signIn.cancel"]').click();
  await form.waitFor({ state: "hidden", timeout: 15_000 });
};
const peersOf = (page: Seat["page"]) => page.locator("[id='s-presence-peers'] [data-row-id^='peer:']:not([data-row-id='peer:overflow'])").evaluateAll(nodes => nodes.map(node => ({ id: node.getAttribute("data-row-id") ?? "", text: (node.textContent ?? "").replace(/\s+/gu, " ").trim(), label: node.getAttribute("aria-label"), color: getComputedStyle(node).getPropertyValue("--presence-color") || getComputedStyle(node).color })));
const frameMs = (page: Seat["page"]) => page.evaluate(() => new Promise<number>(resolve => { const started = performance.now(); requestAnimationFrame(() => resolve(Math.round(performance.now() - started))); }));

/** 👥️ Two different hub users (`user1`/`user2` of the dev-collaboration harness, signed in through the shell's own hub form) open one sourcing curation document of a shared space on the hub-linked serve (`SOURCING_HUB_SERVE_URL`, official serve target behind the link relay `presence-live-relay.ts` whose control port is `SOURCING_RELAY_CONTROL`): roster, hover and selection marks both ways, event-sourced curation edits both ways, and a real 5 s link cut that neither freezes nor loses an edit. */
async function hubSteps(browser: Browser, language: "en" | "de") {
  const [h1, h2] = humans;
  const a = await session(browser, language);
  const b = await session(browser, language);
  const prerequisite = async (...args: Parameters<Seat["step"]>) => {
    await a.step(...args);
    return verdicts.at(-1)?.pass === true;
  };
  const seats = [[a, h1], [b, h2]] as const;
  const rowIn = (scope: Locator, id: string) => scope.locator(`tbody tr[data-row-id="${id}"]`);
  const counts = (scope: Locator) => scope.locator("tbody tr[data-row-id]").evaluateAll(rows => Object.fromEntries(rows.map(row => [row.getAttribute("data-row-id") ?? "", Number((row.querySelector("input[role=spinbutton]") as HTMLInputElement | null)?.value ?? "NaN")])));
  const marked = (s: Seat, id: string) => rowIn(s.pool(), id).evaluate(row => ({ marks: row.getAttribute("data-peer-marks"), description: row.getAttribute("aria-description") }));
  const type = async (s: Seat, id: string, value: number) => {
    const box = rowIn(s.pool(), id).getByRole("spinbutton").first();
    await box.click();
    await box.fill(String(value));
    await box.press("Enter");
    await s.eventually(async () => assert.equal(await box.inputValue(), String(value)));
  };
  const [{ objectId: first }, { objectId: second }] = oracle.curated;
  const share = { en: { studio: /studio/iu, visibility: /public/iu, role: /author/iu, open: /^open\b/iu, share: /^share\b/iu }, de: { studio: /studio/iu, visibility: /öffentlich/iu, role: /autor/iu, open: /^öffnen\b/iu, share: /^teilen\b/iu } }[language];
  let spaceId = "";
  let artifactId = "";
  let artifactName = "";
  const replayFaults: string[] = [];
  try {
    const sourcing = hubOnly ? await trustedSourcing(hubServe!) : undefined;
    const observations = [sourcing?.observe(a), sourcing?.observe(b)];
    if (!await prerequisite("hub: two different users sign in through the shell's hub form", async () => {
      for (const [s, human] of seats) {
        await s.page.goto(hubServe!, { waitUntil: "domcontentloaded", timeout: 180_000 });
        await nodeKey(s.page, "s-home-create-space").waitFor({ state: "attached", timeout: 180_000 });
        await signIn(s.page, human.email, human.password);
        await s.settle(8000);
      }
      return { users: humans.map(human => human.email) };
    })) return;
    if (sourcing && !await prerequisite("hub: both signed-in sessions verify published sourcing extensions", async () => ({ generationId: sourcing.generationId, publishedExtensions: await Promise.all([a, b].map(seat => sourcing.extensions(seat))) }))) return;
    if (!await prerequisite("hub: user1 creates and shares a space; user2 opens it, both see the studio", async () => {
      const name = `Presence ${language} ${Date.now() % 100000}`;
      await activate(a.page, "s-home-create-space");
      await dialogOf(a.page).waitFor({ state: "visible", timeout: 20_000 });
      await a.page.locator("#name").fill(name);
      await pick(a.page, "kind", share.studio);
      await pick(a.page, "visibility", share.visibility);
      await submit(a.page);
      spaceId = await namedRow(a.page, "space", name);
      await rowAction(a.page, "space", spaceId, share.share);
      await dialogOf(a.page).waitFor({ state: "visible", timeout: 20_000 });
      await a.page.locator("#email").fill(h2.email);
      await pick(a.page, "role", share.role);
      await submit(a.page);
      assert.equal(await namedRow(b.page, "space", name, 120_000), spaceId);
      for (const s of [a, b]) {
        await s.page.goto(`${new URL(hubServe!).origin}/spaces/${spaceId}`, { waitUntil: "domcontentloaded" });
        await nodeKey(s.page, "s-space-create-artifact").waitFor({ state: "attached", timeout: 90_000 });
        await s.settle(6000);
      }
      return { spaceId };
    })) return;
    if (!await prerequisite("hub: user1 creates a sourcing curation document and user2 opens the same one", async () => {
      const name = artifactName = `Curation ${language} ${Date.now() % 100000}`;
      await activate(a.page, "s-space-create-artifact");
      await dialogOf(a.page).waitFor({ state: "visible", timeout: 20_000 });
      await a.page.locator("#name").fill(name);
      await a.page.locator('[id="kindChoice"]').focus();
      await a.page.keyboard.press("Enter");
      await a.page.locator('[role="option"]').first().waitFor({ state: "visible", timeout: 60_000 });
      const options = await a.page.locator('[role="option"]').evaluateAll(nodes => nodes.map(node => ({ value: node.getAttribute("data-value") ?? "", text: node.textContent ?? "" })));
      const kind = options.find(option => /sourcing/iu.test(option.value) || /sourcing|beschaffung/iu.test(option.text));
      assert.ok(kind, `no sourcing kind among ${JSON.stringify(options.map(option => option.text))}`);
      await a.page.locator(`[role="option"][data-value="${kind.value.replace(/"/gu, '\\"')}"]`).first().click();
      await submit(a.page);
      artifactId = await namedRow(a.page, "artifact", name);
      await a.pool().waitFor({ state: "visible", timeout: 180_000 });
      assert.equal(await namedRow(b.page, "artifact", name, 120_000), artifactId);
      await rowAction(b.page, "artifact", artifactId, share.open);
      await b.pool().waitFor({ state: "visible", timeout: 180_000 });
      for (const s of [a, b]) await s.settle(4000);
      return { artifactId, kind: kind.text };
    })) return;
    if (sourcing) await a.step("hub: both browsers execute the sourcing module from the trusted generation", async () => {
      const browserModules = await Promise.all(observations.map(observe => observe?.()));
      return { generationId: sourcing.generationId, ...sourcing.entry, moduleUrl: sourcing.moduleUrl, browserModules };
    });
    await a.step("presence: each user's roster lists the other user, accessibly named in the language", async () => {
      for (const [s, other] of [[a, h2], [b, h1]] as const) {
        await s.eventually(async () => assert.equal((await peersOf(s.page)).length, 1), 60_000);
        const element = s.page.locator("[id='s-presence-peers']");
        assert.equal(await element.getAttribute("role"), "list");
        assert.equal(await element.getAttribute("aria-label"), roster[language].label);
        const [peer] = await peersOf(s.page);
        assert.ok(peer.text.length > 0 || (peer.label ?? "").length > 0, "the peer entry has no name");
        assert.ok(`${peer.text} ${peer.label}`.includes(other.display), `${other.display} is not named in ${JSON.stringify(peer)}`);
      }
      const [pa] = await peersOf(a.page);
      const [pb] = await peersOf(b.page);
      assert.notEqual(pa.id, pb.id);
      return { seenByUser1: pa, seenByUser2: pb };
    });
    await a.step("presence: user1's hover and selection of a Pool row mark that row for user2, localized, and not for user1", async () => {
      await rowIn(a.pool(), first).hover();
      await b.eventually(async () => assert.match((await marked(b, first)).marks ?? "", /hover/u), 30_000);
      await rowIn(a.pool(), first).click();
      await b.eventually(async () => assert.match((await marked(b, first)).marks ?? "", /selection:/u), 30_000);
      const seen = await marked(b, first);
      assert.match(seen.description ?? "", language === "en" ? /'s selection/u : /Auswahl von /u);
      assert.ok(!/selection:/u.test((await marked(a, first)).marks ?? ""));
      return { target: first, ...seen };
    });
    await a.step("presence: user2's Grid marks the object user1 selected", async () => {
      await b.eventually(async () => assert.ok((await b.page.locator("[data-testid=peer-selection]").count()) > 0), 30_000);
      return { grid: await b.page.locator("[data-testid=peer-selection]").evaluateAll(marks => marks.map(mark => mark.getAttribute("aria-label"))) };
    });
    await a.step("presence: user2's selection and hover mark the row for user1", async () => {
      await rowIn(b.pool(), second).hover();
      await a.eventually(async () => assert.match((await marked(a, second)).marks ?? "", /hover/u), 30_000);
      await rowIn(b.pool(), second).click();
      await a.eventually(async () => assert.match((await marked(a, second)).marks ?? "", /selection:/u), 30_000);
      return { target: second, ...(await marked(a, second)) };
    });
    await a.step("sync: user1's curation edit appears for user2 through the hub", async () => {
      await type(a, first, oracle.curated[0].count);
      await b.eventually(async () => assert.equal((await counts(b.curated()))[first], oracle.curated[0].count), 30_000);
      return { id: first, count: oracle.curated[0].count };
    });
    await a.step("sync: user2's curation edit appears for user1 and both documents converge", async () => {
      await type(b, second, oracle.curated[1].count);
      await a.eventually(async () => assert.equal((await counts(a.curated()))[second], oracle.curated[1].count), 30_000);
      const [ca, cb] = [await counts(a.curated()), await counts(b.curated())];
      assert.deepEqual(ca, cb);
      return { converged: ca };
    });
    if (relayControl !== undefined) {
      await a.step("link: a 5 s link cut neither freezes the shell nor loses an edit typed during it, and both resync", async () => {
        const before = await counts(a.curated());
        const cutStarted = Date.now();
        const cut = await fetch(`${relayControl}/cut/5000`);
        assert.ok(cut.ok && await cut.text() === "cut", `relay cut failed: ${cut.status}`);
        await a.settle(500);
        const frames = [await frameMs(a.page), await frameMs(b.page)];
        assert.ok(frames.every(ms => ms < 2000), `frozen frames ${frames}`);
        await type(a, first, oracle.curated[0].count + 2);
        assert.ok(Date.now() - cutStarted < 5000, "the edit was not completed during the link cut");
        await a.settle(6000);
        await b.eventually(async () => assert.equal((await counts(b.curated()))[first], oracle.curated[0].count + 2), 60_000);
        for (const s of [a, b]) await s.eventually(async () => assert.equal((await peersOf(s.page)).length, 1), 60_000);
        assert.equal(await a.page.getByText(/fresh authoritative restore|autoritative Wiederherstellung/u).count(), 0);
        assert.equal(await b.page.getByText(/fresh authoritative restore|autoritative Wiederherstellung/u).count(), 0);
        assert.deepEqual(await counts(a.curated()), await counts(b.curated()));
        await type(b, second, oracle.curated[1].count + 1);
        await a.eventually(async () => assert.equal((await counts(a.curated()))[second], oracle.curated[1].count + 1), 30_000);
        return { before, frames, after: await counts(b.curated()) };
      });
    }
    const expected = {
      [first]: oracle.curated[0].count + (relayControl === undefined ? 0 : 2),
      [second]: oracle.curated[1].count + (relayControl === undefined ? 0 : 1),
    };
    await a.step("presence: user1 leaves and user2's roster and marks clear", async () => {
      await a.eventually(async () => assert.deepEqual(await counts(a.curated()), expected), 30_000);
      await b.eventually(async () => assert.deepEqual(await counts(b.curated()), expected), 30_000);
      await a.context.close();
      await b.eventually(async () => assert.equal((await peersOf(b.page)).length, 0), 60_000);
      await b.eventually(async () => assert.ok(!/selection:/u.test((await marked(b, first)).marks ?? "")), 30_000);
      assert.equal(await b.page.locator("[data-testid=peer-selection]").count(), 0);
      return { left: true, label: peerLabel[language]("user1") };
    });
    await b.shot("hub-final").catch(() => undefined);
    await a.context.close();
    await b.context.close();
    const fresh = await session(browser, language);
    const observeFresh = sourcing?.observe(fresh);
    try {
      await fresh.step("sync: a fresh session reopens the document after both original sessions disconnect", async () => {
        await fresh.page.goto(hubServe!, { waitUntil: "domcontentloaded", timeout: 180_000 });
        await nodeKey(fresh.page, "s-home-create-space").waitFor({ state: "attached", timeout: 180_000 });
        await signIn(fresh.page, h2.email, h2.password);
        await fresh.page.goto(`${new URL(hubServe!).origin}/spaces/${spaceId}`, { waitUntil: "domcontentloaded" });
        await nodeKey(fresh.page, "s-space-create-artifact").waitFor({ state: "attached", timeout: 90_000 });
        assert.equal(await namedRow(fresh.page, "artifact", artifactName, 120_000), artifactId);
        await rowAction(fresh.page, "artifact", artifactId, share.open);
        await fresh.pool().waitFor({ state: "visible", timeout: 180_000 });
        const browserModule = await observeFresh?.();
        await fresh.eventually(async () => assert.deepEqual(await counts(fresh.curated()), expected), 60_000);
        await fresh.eventually(async () => assert.equal((await peersOf(fresh.page)).length, 0), 60_000);
        return { artifactId, reopened: await counts(fresh.curated()), browserModule };
      });
    } finally {
      await fresh.context.close();
      replayFaults.push(...fresh.faults);
    }
  } finally {
    await b.shot("hub-final").catch(() => undefined);
    await writeFile(`${out}/collaboration-hub-console-${language}.txt`, `${[...a.faults, ...b.faults, ...replayFaults].join("\n")}\n`);
    await a.context.close();
    await b.context.close();
  }
}

async function journey(browser: Browser, language: "en" | "de") {
  if (hubOnly) return hubSteps(browser, language);
  const a = await session(browser, language);
  const b = await session(browser, language);
  const rowIn = (scope: Locator, id: string) => scope.locator(`tbody tr[data-row-id="${id}"]`);
  const counts = (scope: Locator) => scope.locator("tbody tr[data-row-id]").evaluateAll(rows => Object.fromEntries(rows.map(row => [row.getAttribute("data-row-id") ?? "", Number((row.querySelector("input[role=spinbutton]") as HTMLInputElement | null)?.value ?? "NaN")])));
  const boot = async (s: typeof a) => {
    await s.page.goto(url);
    assert.match((await awaitBeacon(s.page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(s.page);
    await s.settle(3000);
  };
  const type = async (s: typeof a, id: string, value: number) => {
    const box = rowIn(s.pool(), id).getByRole("spinbutton").first();
    await box.click();
    await box.fill(String(value));
    await box.press("Enter");
    await s.eventually(async () => assert.equal(await box.inputValue(), String(value)));
  };
  const rosterOf = (s: typeof a) => s.page.locator("[id='s-presence-peers']");
  try {
    await boot(a);
    await boot(b);

    await a.step("presence: a lone session announces an accessible, localized empty roster", async () => {
      const element = rosterOf(a);
      assert.equal(await element.getAttribute("role"), "list");
      assert.equal(await element.getAttribute("aria-label"), roster[language].label);
      assert.equal((await element.innerText()).trim(), roster[language].empty);
      assert.equal(await element.locator("[data-row-id^='peer:']").count(), 0);
      return { label: roster[language].label, empty: roster[language].empty };
    });

    await a.step("presence: two browser contexts of one host stay isolated and each reports a lone roster", async () => {
      const [first, second] = oracle.curated;
      await type(a, first.objectId, first.count);
      await a.eventually(async () => assert.equal((await counts(a.curated()))[first.objectId], first.count));
      await b.settle(2000);
      const seen = await counts(b.curated());
      assert.ok(!(first.objectId in seen), `the second context saw ${JSON.stringify(seen)}`);
      for (const s of [a, b]) assert.equal((await rosterOf(s).innerText()).trim(), roster[language].empty);
      await type(a, first.objectId, 0);
      return { first: first.objectId, second: second.objectId, secondContextRows: Object.keys(seen).length };
    });

    await a.step("catalog:out: the curated kinds and counts typed in the UI equal the oracle the port tests assert", async () => {
      for (const row of oracle.curated) await type(a, row.objectId, row.count);
      const shown = await counts(a.curated());
      const expected = Object.fromEntries(oracle.expected.curated.map(row => [row.id, row.count]));
      assert.deepEqual(shown, expected);
      assert.deepEqual(Object.keys(shown).sort(), [...oracle.expected.objectKindIds].sort());
      assert.equal(Object.values(shown).reduce((sum, count) => sum + count, 0), oracle.expected.totalCount);
      const names = [...stockNames[language].kinds, ...stockNames[language].reuseRows];
      const text = await a.curated().innerText();
      for (const id of oracle.expected.objectKindIds) assert.ok(text.includes(names[stockIds.indexOf(id)]), `${id} is not named in ${language}`);
      return { shown, total: oracle.expected.totalCount };
    });

    await a.step("catalog:out: removing a curated kind removes it from the state the port exports", async () => {
      const [gone] = oracle.expected.curated;
      await type(a, gone.id, 0);
      await a.eventually(async () => assert.ok(!(gone.id in (await counts(a.curated())))));
      const rest = await counts(a.curated());
      assert.deepEqual(rest, Object.fromEntries(oracle.expected.curated.slice(1).map(row => [row.id, row.count])));
      return { rest };
    });

    if (hubServe !== undefined) await hubSteps(browser, language);
  } finally {
    await a.shot("final").catch(() => undefined);
    await writeFile(`${out}/collaboration-console-${language}.txt`, `${[...a.faults, ...b.faults].join("\n")}\n`);
    await a.context.close();
    await b.context.close();
  }
}

await runJourneys("collaboration", journey);
