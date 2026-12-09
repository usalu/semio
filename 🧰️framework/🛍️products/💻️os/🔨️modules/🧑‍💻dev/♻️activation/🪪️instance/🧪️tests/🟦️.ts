/** 🪪️ Law: two agents serve the same variant concurrently, each from its own leased instance (own port, receipt and module root), and one agent's rebuild reaches only its own server as exactly one per-component `built` event, with no full reload, no restart and no byte change on the other agent's server or page.
 * Expectations live in the language-agnostic `🧫️fixtures/🔣️.json`; oracles: Python `hashlib` and closed schema rules (`./🐍️.py`), Ajv 2020 for lease admission, Vite's real dev server with the real activation plugin and the real static module mount, and Chromium as the journey page. The live law launches a browser, so it runs from the `long` level on.
 * @see ../🟦️.ts */
import Ajv2020 from "ajv/dist/2020.js";
import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, posix, win32 } from "node:path";
import { fileURLToPath } from "node:url";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { requireTestToolV1 } from "@semio-tech/process/testing/toolchain";
import { launchBrowserV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, nextActivationReceipt, readActivationReceipt } from "../../🟦️.ts";
import { activationComponentDigestV1, activationFilesDigest } from "../../🔖️identity/🟦️.ts";
import { devStreamMuxServer } from "../../../🔌️vite-plugins/🔀️stream-mux-server/🟦️.ts";
import { semioActivationVitePlugin } from "../../../🔌️vite-plugins/🚀️activation-vite-plugin/🟦️.ts";
import { staticDirMountVitePlugins } from "../../../../../../../🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import cutInventory from "./🧫️fixtures/cut-inventory.json" with { type: "json" };
import { allocateServeInstancePortV1, claimServeInstanceV1, listServeInstancesV1, parseServeInstanceLeaseV1, publishServeInstanceLeaseV1, readServeInstanceLeaseV1, releaseServeInstanceV1, seedServeInstanceV1, serveInstanceDataDirectoryV1, serveInstanceNeedsLocalDataV1, serveInstanceEnvironmentV1, serveInstanceLayoutV1, serveInstanceOwnerKeyV1, serveInstanceRootsV1, stageServeInstanceComponentV1, type ServeInstanceLayoutV1, type ServeInstanceLeaseV1 } from "../🟦️.ts";

const workspace = findWorkspaceRoot(), here = dirname(fileURLToPath(import.meta.url)), run = randomUUID().slice(0, 8), roots: string[] = [];
const longLevel = ["long", "exhaustive"].includes(process.env.SEMIO_TEST_LEVEL ?? "");
const layout = (name: string, variant = vectors.isolation.variant): ServeInstanceLayoutV1 => { const value = serveInstanceLayoutV1(workspace, `test-${name}-${run}`, variant, "prototype"); roots.push(value.root); return value; };
const lease = (target: ServeInstanceLayoutV1, pid: number, port = 51000): ServeInstanceLeaseV1 => ({ version: 1, owner: target.owner, variant: target.variant, profile: target.profile, pid, port, origin: `http://127.0.0.1:${port}`, state: "starting", startedAtMs: 1 });
const sha = (text: string) => createHash("sha256").update(text).digest("hex");

function pythonOracle(): { failures: string[]; coreDigests: { before: string; after: string }; bridgeRebuildDigest: string; dataPaths: Record<string, string> } {
  const oracle = spawnSync(requireTestToolV1("python"), ["-I", join(here, "🐍️.py")], { encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  return JSON.parse(oracle.stdout);
}

afterAll(() => { for (const root of roots) rmSync(root, { recursive: true, force: true }); });

describe("serve instance vectors", () => {
  test("local data policy keeps owner, variant and profile isolated across platforms", () => {
    const oracle = pythonOracle().dataPaths;
    for (const row of vectors.dataPaths) {
      const path = row.platform === "win32" ? win32 : posix;
      const directory = serveInstanceDataDirectoryV1(row.root, { owner: row.owner, variant: row.variant, profile: row.profile as "prototype" | "release" }, path);
      expect(directory).toBe(oracle[row.name]);
      expect(Buffer.byteLength(directory + schema.definitions.DataPolicy.const.documentSuffix, "utf8")).toBeLessThanOrEqual(256);
    }
    expect(new Set(Object.values(oracle)).size).toBe(vectors.dataPaths.length);
    const root = vectors.dataPaths[0].root, identity = { owner: "agent-a", variant: "stdio-pdf-1-7", profile: "prototype" as const };
    const selected = serveInstanceDataDirectoryV1(root, identity, posix);
    expect(serveInstanceDataDirectoryV1(root, identity, posix)).toBe(selected);
    expect(new Set([selected, serveInstanceDataDirectoryV1(root, { ...identity, owner: "agent-b" }, posix), serveInstanceDataDirectoryV1(root, { ...identity, variant: "s" }, posix), serveInstanceDataDirectoryV1(root, { ...identity, profile: "release" }, posix)]).size).toBe(4);
    for (const row of vectors.dataDecisions) expect(serveInstanceNeedsLocalDataV1({ ...row, profile: row.profile as "prototype" | "release", dataDir: "dataDir" in row ? row.dataDir : undefined, hubUrl: "hubUrl" in row ? row.hubUrl : undefined }), row.name).toBe(row.own);
    expect(() => serveInstanceDataDirectoryV1("/" + "x".repeat(130), { owner: "agent", variant: "s", profile: "prototype" }, posix)).toThrow("cannot fit");
  });
  test("owner keys and lease admission agree with the Python oracle", () => {
    expect(pythonOracle().failures).toEqual([]);
    for (const row of vectors.ownerKeys) expect(serveInstanceOwnerKeyV1(row.owner)).toBe(row.key);
  });
  test("lease admission agrees with Ajv 2020", () => {
    const ajv = new Ajv2020({ strict: false }).compile(schema);
    for (const row of vectors.leases) {
      const ours = (() => { try { parseServeInstanceLeaseV1(row.value); return true; } catch { return false; } })();
      expect([row.name, ours]).toEqual([row.name, row.admitted]);
      expect([row.name, ajv(row.value)]).toEqual([row.name, row.admitted]);
    }
  });
});

describe("serve instance lease", () => {
  test("owners and variants never share a root, and roots stay inside the instances partition", () => {
    const a = layout("a"), b = layout("b"), c = layout("a", "other");
    expect(new Set([a.root, b.root, c.root]).size).toBe(3);
    expect(serveInstanceRootsV1(workspace, "prototype", serveInstanceEnvironmentV1(a))?.moduleRoot).toBe(a.modules);
    expect(serveInstanceRootsV1(workspace, "prototype", {})).toBeUndefined();
    expect(() => serveInstanceRootsV1(workspace, "prototype", { SEMIO_DEV_SERVE_INSTANCE_ROOT: tmpdir() })).toThrow();
    expect(() => serveInstanceRootsV1(workspace, "prototype", { SEMIO_DEV_SERVE_INSTANCE_ROOT: join(a.root, "..") })).toThrow();
  });
  test("one live holder; its owner reuses it; a dead holder is taken over; only the holder publishes and releases", () => {
    const a = layout("lease"), live = new Set([10, 20]), alive = (pid: number) => live.has(pid);
    expect(claimServeInstanceV1(a, lease(a, 10), alive).role).toBe("holder");
    const second = claimServeInstanceV1(a, lease(a, 20, 51001), alive);
    expect(second.role === "running" && second.lease.pid).toBe(10);
    expect(() => publishServeInstanceLeaseV1(a, { ...lease(a, 20), state: "serving" })).toThrow();
    publishServeInstanceLeaseV1(a, { ...lease(a, 10), state: "serving" });
    expect(readServeInstanceLeaseV1(a)?.state).toBe("serving");
    expect(listServeInstancesV1(workspace, "prototype", alive).some(row => row.owner === a.owner)).toBe(true);
    live.delete(10);
    expect(claimServeInstanceV1(a, lease(a, 20, 51001), alive).role).toBe("holder");
    releaseServeInstanceV1(a, 10);
    expect(readServeInstanceLeaseV1(a)?.pid).toBe(20);
    releaseServeInstanceV1(a, 20);
    expect(readServeInstanceLeaseV1(a)).toBeUndefined();
  });
  test("serve inventory remains inside its exact source-cut scope", () => {
    const cut = (digest: string | null) => digest === null ? undefined : { version: 1 as const, sourceDigest: digest };
    const owner = `test-cut-${run}`, variant = vectors.isolation.variant;
    for (const row of cutInventory.instances) {
      const owned = serveInstanceLayoutV1(workspace, owner, variant, "prototype", cut(row.digest));
      roots.push(owned.root);
      expect(claimServeInstanceV1(owned, lease(owned, row.pid), () => false).role).toBe("holder");
    }
    const alive = (pid: number) => cutInventory.instances.some(row => row.pid === pid && row.alive);
    const sql = "import json,sqlite3,sys; f=json.load(sys.stdin); d=sqlite3.connect(':memory:'); d.execute('create table leases (digest,pid,alive)'); d.executemany('insert into leases values (:digest,:pid,:alive)',f['instances']); print(json.dumps([[p for p, in d.execute('select pid from leases where digest is ? and alive order by pid',(v['digest'],))] for v in f['selections']]))";
    const oracle = spawnSync(requireTestToolV1("python"), ["-I", "-c", sql], { input: JSON.stringify(cutInventory), encoding: "utf8" });
    expect(oracle.status, oracle.stderr).toBe(0);
    expect(JSON.parse(oracle.stdout)).toEqual(cutInventory.selections.map(row => row.pids));
    for (const row of cutInventory.selections) {
      expect(listServeInstancesV1(workspace, "prototype", alive, cut(row.digest)).filter(value => value.owner === owner).map(value => value.pid)).toEqual(row.pids);
    }
  });
  test("operating-system ports are distinct and outside the catalog range", async () => {
    const ports = await Promise.all([allocateServeInstancePortV1(), allocateServeInstancePortV1()]);
    for (const port of ports) expect(port < 6012 || port > 6205).toBe(true);
  });
});

/** 🏗️ A shared build output holding every fixture component in its `before` state. */
function sharedBuild(): Readonly<{ root: string; font: string; receipt(): Promise<ReturnType<typeof nextActivationReceipt>>; write(pluginId: string, text: string): void }> {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-instance-")), byId = new Map(vectors.isolation.components.map(row => [row.pluginId, row]));
  const write = (pluginId: string, text: string) => { const directory = join(root, byId.get(pluginId)!.directoryName); mkdirSync(directory, { recursive: true }); writeFileSync(join(directory, "🌉️bridge.js"), text); };
  mkdirSync(join(root, "🪞️vendor"), { recursive: true }); writeFileSync(join(root, "🪞️vendor", "shim.js"), "export {};\n");
  mkdirSync(join(root, "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim"), { recursive: true });
  mkdirSync(join(root, "🧵️shard"), { recursive: true });
  const font=join(root,"font.bin");writeFileSync(font,"fixture font");
  for (const row of vectors.isolation.components) write(row.pluginId, row.before);
  const receipt=async()=>{const support=await activationFilesDigest(new Map([["🔤️guestslim-typst-fonts.bin",font]]));const rows=await Promise.all(vectors.isolation.components.map(async row=>({pluginId:row.pluginId,artifactSha256:sha(support+await activationComponentDigestV1(join(root,row.directoryName)))})));return nextActivationReceipt(vectors.isolation.variant,"prototype",rows,undefined,100);};
  return { root, font, write, receipt };
}
const directoryOf = (pluginId: string) => vectors.isolation.components.find(row => row.pluginId === pluginId)!.directoryName;

describe("serve instance staging", () => {
  test("extension installation completes before the private receipt is published", async () => {
    const shared = sharedBuild(), target = layout("publication"), pluginId = vectors.isolation.rebuilt, directoryName = directoryOf(pluginId);
    const input = { sourceModuleRoot: shared.root, pluginId, directoryName };
    await stageServeInstanceComponentV1(target, input);
    const original = readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8");
    const rebuilt = vectors.isolation.components.find(row => row.pluginId === pluginId)!;
    shared.write(pluginId, rebuilt.after!);
    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    let hookSource = "";
    const pending = stageServeInstanceComponentV1(target, { ...input, beforePublish: async (_receipt, source) => { hookSource = source; await gate; } });
    await new Promise(resolve => setTimeout(resolve, 30));
    const during = readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8");
    release();
    await pending;
    expect(during).toBe(original);
    expect(hookSource).toBe(join(shared.root, directoryName));
    expect(readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8")).not.toBe(original);
    let repaired = false;
    expect((await stageServeInstanceComponentV1(target, { ...input, beforePublish: async () => { repaired = true; } })).changed).toBe(false);
    expect(repaired).toBe(true);
    const current = readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8");
    shared.write(pluginId, rebuilt.before);
    await expect(stageServeInstanceComponentV1(target, { ...input, beforePublish: async () => { throw Error("install-failed"); } })).rejects.toThrow("install-failed");
    expect(readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8")).toBe(current);
    expect(readFileSync(join(target.modules, directoryName, "🌉️bridge.js"), "utf8")).toBe(rebuilt.after);
    rmSync(shared.root, { recursive: true, force: true });
  });

  test("a receipt that omits the support digest is refused instead of seeded", async () => {
    const shared = sharedBuild(), target = layout("outdated-receipt");
    const outdated = nextActivationReceipt(vectors.isolation.variant, "prototype", await Promise.all(vectors.isolation.components.map(async row => ({ pluginId: row.pluginId, artifactSha256: await activationComponentDigestV1(join(shared.root, row.directoryName)) }))), undefined, 100);
    await expect(seedServeInstanceV1(target, { sourceModuleRoot: shared.root, sourceReceipt: outdated, directoryName: directoryOf, fontAsset: shared.font })).rejects.toThrow("Activation artifact differs");
    expect(existsSync(join(target.activation, ACTIVATION_RECEIPT_FILE))).toBe(false);
  });
  test("a changed core stages and publishes even when its bridge is unchanged", async () => {
    const shared = sharedBuild(), a = layout("core-a"), b = layout("core-b");
    const pluginId = vectors.isolation.rebuilt, directoryName = directoryOf(pluginId), core = vectors.coreOnlyRebuild;
    const input = { sourceModuleRoot: shared.root, pluginId, directoryName };
    const source = join(shared.root, directoryName, core.file);
    const expected = pythonOracle().coreDigests;
    try {
      mkdirSync(dirname(source), { recursive: true });
      writeFileSync(source, core.before);
      for (const target of [a, b]) await seedServeInstanceV1(target, { sourceModuleRoot: shared.root, sourceReceipt: await shared.receipt(), directoryName: directoryOf, fontAsset:shared.font });
      const original = readActivationReceipt(a.activation).plugins.find(row => row.pluginId === pluginId);
      writeFileSync(source, core.after);

      await expect(stageServeInstanceComponentV1(a, { ...input, signal: AbortSignal.abort() })).rejects.toThrow();
      expect(readFileSync(join(a.modules, directoryName, core.file), "utf8")).toBe(core.before);

      const empty = layout("core-stale");
      await expect(stageServeInstanceComponentV1(empty, { ...input, expectedSourceDigest: expected.before })).rejects.toThrow("Browser component changed during staging");
      expect(existsSync(join(empty.activation, ACTIVATION_RECEIPT_FILE))).toBe(false);

      const installedNames = new Set(readdirSync(a.modules));
      await expect(stageServeInstanceComponentV1(a, { ...input, beforePublish: () => {
        const stages = readdirSync(a.modules).filter(name => !installedNames.has(name));
        expect(stages).toHaveLength(1);
        writeFileSync(join(a.modules, stages[0]!, core.file), core.before);
      } })).rejects.toThrow("Browser component changed before publication");
      expect(readActivationReceipt(a.activation).plugins.find(row => row.pluginId === pluginId)).toEqual(original);
      expect(readFileSync(join(a.modules, directoryName, core.file), "utf8")).toBe(core.before);

      expect((await stageServeInstanceComponentV1(a, input)).changed).toBe(true);
      expect(original?.artifactSha256).toBe(expected.before);
      expect(readActivationReceipt(a.activation).plugins.find(row => row.pluginId === pluginId)?.artifactSha256).toBe(expected.after);
      expect(readFileSync(join(a.modules, directoryName, core.file), "utf8")).toBe(core.after);
      expect(readFileSync(join(b.modules, directoryName, core.file), "utf8")).toBe(core.before);
      expect((await stageServeInstanceComponentV1(a, input)).changed).toBe(false);
    } finally {
      rmSync(shared.root, { recursive: true, force: true });
    }
  });

  test("a rebuild stages into one instance only and changes only that component's row", async () => {
    const shared = sharedBuild(), a = layout("stage-a"), b = layout("stage-b");
    for (const target of [a, b]) expect((await seedServeInstanceV1(target, { sourceModuleRoot: shared.root, sourceReceipt: await shared.receipt(), directoryName: directoryOf, fontAsset:shared.font, now: 100 })).every(row => row.changed)).toBe(true);
    const before = { a: readActivationReceipt(a.activation), b: readFileSync(join(b.activation, ACTIVATION_RECEIPT_FILE), "utf8") };
    const rebuilt = vectors.isolation.components.find(row => row.pluginId === vectors.isolation.rebuilt)!;
    shared.write(rebuilt.pluginId, rebuilt.after!);
    expect(await stageServeInstanceComponentV1(a, { sourceModuleRoot: shared.root, pluginId: rebuilt.pluginId, directoryName: rebuilt.directoryName, now: 200 })).toEqual({ pluginId: rebuilt.pluginId, changed: true, artifactSha256: pythonOracle().bridgeRebuildDigest });
    expect((await stageServeInstanceComponentV1(a, { sourceModuleRoot: shared.root, pluginId: rebuilt.pluginId, directoryName: rebuilt.directoryName, now: 300 })).changed).toBe(false);
    const after = readActivationReceipt(a.activation);
    for (const id of vectors.isolation.expect.a.unchangedRows) expect(after.plugins.find(row => row.pluginId === id)).toEqual(before.a.plugins.find(row => row.pluginId === id)!);
    expect(readFileSync(join(a.modules, rebuilt.directoryName, "🌉️bridge.js"), "utf8")).toBe(rebuilt.after!);
    expect(readFileSync(join(b.modules, rebuilt.directoryName, "🌉️bridge.js"), "utf8")).toBe(rebuilt.before);
    expect(readFileSync(join(b.activation, ACTIVATION_RECEIPT_FILE), "utf8")).toBe(before.b);
    rmSync(shared.root, { recursive: true, force: true });
  });
});

describe.skipIf(!longLevel)("two agents, two private servers", () => {
  test("one agent's rebuild reloads one component on its own server and nothing on the other", async () => {
    const { createServer } = await import("vite"), shared = sharedBuild(), names = ["a", "b"] as const, browser = await launchBrowserV1({ headless: true });
    const core = vectors.coreOnlyRebuild, pluginId = vectors.isolation.rebuilt, directoryName = directoryOf(pluginId);
    const coreSource = join(shared.root, directoryName, core.file);
    mkdirSync(dirname(coreSource), { recursive: true });
    writeFileSync(coreSource, core.before);
    const sandbox = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-instance-page-"));
    writeFileSync(join(sandbox, "index.html"), `<!doctype html><script type="module">const n=Number(sessionStorage.getItem("loads")??0)+1;sessionStorage.setItem("loads",String(n));window.__loads=n;window.__served=[];setInterval(async()=>{const r=await fetch(document.body.dataset.bridge+"?t="+Date.now());window.__served.push((await r.text()).match(/"(\\w+)"/)[1]);},100);</script><body></body>`);
    const instances = await Promise.all(names.map(async name => {
      const target = layout(`live-${name}`), port = await allocateServeInstancePortV1();
      claimServeInstanceV1(target, lease(target, process.pid, port));
      await seedServeInstanceV1(target, { sourceModuleRoot: shared.root, sourceReceipt: await shared.receipt(), directoryName: directoryOf, fontAsset:shared.font, now: 100 });
      const server = await createServer({ root: sandbox, configFile: false, logLevel: "silent", appType: "spa", server: { host: "127.0.0.1", port, strictPort: true, fs: { allow: [sandbox, target.root] } }, plugins: [...staticDirMountVitePlugins(workspace, [{ kind: "static-dir" as const, route: `/plugin-modules/${directoryOf(vectors.isolation.rebuilt)}`, root: relative(workspace, join(target.modules, directoryOf(vectors.isolation.rebuilt))) }]), semioActivationVitePlugin({ receiptDirectory: target.activation, moduleRoot: target.modules, installRoot: target.extensions, components: vectors.isolation.components.map(row => ({ pluginId: row.pluginId, directoryName: row.directoryName, role: "plugin" as const, sourceRoot: sandbox })) })] as unknown as import("vite").PluginOption[] });
      await server.listen();
      const built: string[] = [], reloads: unknown[] = [], mux = devStreamMuxServer(server.httpServer as never), publish = mux.publish.bind(mux), send = server.ws.send.bind(server.ws), http = server.httpServer;
      mux.publish = ((route: string, key: string, event: { kind?: string; pluginId?: string }) => { if (event.kind === "built") built.push(String(event.pluginId)); return publish(route, key, event as never); }) as typeof mux.publish;
      server.ws.send = ((payload: { type?: string }) => { if (payload?.type === "full-reload") reloads.push(payload); return send(payload as never); }) as typeof server.ws.send;
      const page = await (await browser.newContext()).newPage();
      await page.goto(`http://127.0.0.1:${port}/`);
      await page.evaluate(bridge => { document.body.dataset.bridge = bridge; }, `/plugin-modules/${directoryOf(vectors.isolation.rebuilt)}/🌉️bridge.js`);
      return { name, target, server, http, built, reloads, page, port, receipt: () => readFileSync(join(target.activation, ACTIVATION_RECEIPT_FILE), "utf8") };
    }));
    try {
      const [a, b] = instances, bReceipt = b!.receipt(), served = async (row: typeof a) => (await row!.page.evaluate(() => (window as unknown as { __served: string[] }).__served)).at(-1);
      await Promise.all(instances.map(row => row.page.waitForFunction(() => (window as unknown as { __served: string[] }).__served.length > 3)));
      await new Promise(resolve => setTimeout(resolve, 500));
      const rebuilt = vectors.isolation.components.find(row => row.pluginId === vectors.isolation.rebuilt)!;
      shared.write(rebuilt.pluginId, rebuilt.after!);
      await stageServeInstanceComponentV1(a!.target, { sourceModuleRoot: shared.root, pluginId: rebuilt.pluginId, directoryName: rebuilt.directoryName });
      const deadline = Date.now() + vectors.isolation.boundMs;
      while ((await served(a) !== vectors.isolation.expect.a.served || a!.built.length === 0) && Date.now() < deadline) await new Promise(resolve => setTimeout(resolve, 100));
      await new Promise(resolve => setTimeout(resolve, 1000));
      for (const row of instances) {
        const expected = vectors.isolation.expect[row.name];
        expect([row.name, row.built]).toEqual([row.name, expected.builtEvents]);
        expect([row.name, row.reloads.length]).toEqual([row.name, expected.fullReloads]);
        expect([row.name, await row.page.evaluate(() => (window as unknown as { __loads: number }).__loads)]).toEqual([row.name, expected.pageLoads]);
        expect([row.name, await served(row)]).toEqual([row.name, expected.served]);
        expect(row.server.httpServer).toBe(row.http);
        expect(row.http?.listening).toBe(true);
      }
      expect(b!.receipt()).toBe(bReceipt);

      const getCore = (port: number) => fetch(new URL(`/plugin-modules/${directoryName}/${core.file}`, `http://127.0.0.1:${port}`)).then(response => response.text());
      expect(await getCore(a!.port)).toBe(core.before);
      writeFileSync(coreSource, core.after);
      const eventsBefore = a!.built.length;
      expect((await stageServeInstanceComponentV1(a!.target, { sourceModuleRoot: shared.root, pluginId, directoryName })).changed).toBe(true);
      const coreDeadline = Date.now() + vectors.isolation.boundMs;
      while (a!.built.length === eventsBefore && Date.now() < coreDeadline) await new Promise(resolve => setTimeout(resolve, 100));
      expect(a!.built.slice(eventsBefore)).toEqual([pluginId]);
      expect(b!.built).toEqual([]);
      expect(await getCore(a!.port)).toBe(core.after);
      expect(await getCore(b!.port)).toBe(core.before);
    } finally {
      await browser.close();
      for (const row of instances) { await row.server.close(); releaseServeInstanceV1(row.target, process.pid); }
      rmSync(shared.root, { recursive: true, force: true }); rmSync(sandbox, { recursive: true, force: true });
    }
  }, 120_000);
});
