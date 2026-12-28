import { extensionPackageFixtureV1 } from "../../📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import * as ModuleUnderTest from "../../📥️installation/🟦️.ts";
import * as Dep0 from "@semio-tech/plugin-registry/deployment";
import * as Dep1 from "../../🟦️.ts";
import * as Dep2 from "@semio-tech/framework-os";
import * as Dep3 from "node:fs";
import * as Dep4 from "@semio-tech/framework/identity/installation";
import * as Dep5 from "node:path";
import * as Dep6 from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { writeFileSync } from "node:fs";
import labelSchema from "../../../../../../../🔨️modules/🖱️ui/🌐️locale/🧬️schema/🏷️localized-label/🔣️.json" with { type: "json" };
import snapshotSchema from "../../../../../../../🔨️modules/🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json" with { type: "json" };
import groupsSchema from "../../📥️installation/🧬️schema/🧲️groups/🔣️.json" with { type: "json" };
import rosterSchema from "../../📥️installation/🧬️schema/📇️roster/🔣️.json" with { type: "json" };
import packageManifestSchema from "../../📦️packaging/🧬️schema/🏷️manifest/🔣️.json" with { type: "json" };
type TestSource = { readonly directory: string; readonly url: string };

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("@semio-tech/framework/identity/installation"), "installationDirectoryCollision" | "installationDirectoryEmoji"> & Pick<typeof import("@semio-tech/plugin-registry/deployment"), "MODULE_EXTENSION_ROUTE"> & Pick<typeof import("../../📥️installation/🟦️.ts"), "EXTENSION_COMPONENT_FILE" | "EXTENSION_INSTALL_PATH" | "EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI" | "EXTENSION_PACKAGE_ENVELOPE_TOKEN" | "createExtensionStore" | "semioExtensionStoreVitePlugin" | "extensionPackageContentHash" | "packExtensionPackage" | "unpackExtensionPackage" | "wrapExtensionPackageEnvelope"> & Pick<typeof import("../../🟦️.ts"), "decodeOwnedZip"> & Pick<typeof import("@semio-tech/framework-os"), "decodePackValue"> & Pick<typeof import("node:fs"), "existsSync" | "mkdtempSync" | "readFileSync" | "rmSync"> & Pick<typeof import("node:os"), "tmpdir"> & Pick<typeof import("node:path"), "join">, source: TestSource): Promise<void> {
  const { EXTENSION_COMPONENT_FILE, EXTENSION_INSTALL_PATH, EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI, EXTENSION_PACKAGE_ENVELOPE_TOKEN, MODULE_EXTENSION_ROUTE, createExtensionStore, semioExtensionStoreVitePlugin, decodeOwnedZip, decodePackValue, existsSync, extensionPackageContentHash, installationDirectoryCollision, installationDirectoryEmoji, join, mkdtempSync, packExtensionPackage, readFileSync, rmSync, tmpdir, unpackExtensionPackage, wrapExtensionPackageEnvelope } = dependencies;
  type ExtensionPackageManifestRecord = import("../../📥️installation/🟦️.ts").ExtensionPackageManifestRecord;

  const { describe, expect, it } = vitest;
  const legacyFflateZip = Uint8Array.from(
    Buffer.from(
      "UEsDBBQAAAgIAAAAIQAAHXf+kQAAAJwAAAAVAAAA8J+bgu+4j21hbmlmZXN0LnNlbWlvY2U11DPSM+ZPy6woKS1K1Tu8JzcnsbSEpSg1MYWxmP/D/OUr3+/oV3CDSDMyCgqws/MkJxYkJmXmZJZkphbzMLIxsfMm5+eVFGUmlZZk5ucV8zCws6dWlKTmpRSzMbNzg5nFQAnPFDZGdtacxKTUHDYWdt6CxOTsxPRUt/yi3MQSVgYw+GDPzl6WWgRSzcYAAFBLAwQUAAAACAAAACEAzjNLHAoAAAAIAAAADgAAAGNvbXBvbmVudC53YXNtY0gszmVkYGAAAFBLAwQUAAAICAAAACEA2f/rzhIAAAAQAAAAGAAAAGFzc2V0cy9pY29ucy/wn6ep77iPLnR4dHMvOrwntSpT4cP8nt73O/q5AFBLAQIUABQAAAgIAAAAIQAAHXf+kQAAAJwAAAAVAAAAAAAAAAAAAAAAAAAAAADwn5uC77iPbWFuaWZlc3Quc2VtaW9QSwECFAAUAAAACAAAACEAzjNLHAoAAAAIAAAADgAAAAAAAAAAAAAAAADEAAAAY29tcG9uZW50Lndhc21QSwECFAAUAAAICAAAACEA2f/rzhIAAAAQAAAAGAAAAAAAAAAAAAAAAAD6AAAAYXNzZXRzL2ljb25zL/Cfp6nvuI8udHh0UEsFBgAAAAADAAMAxQAAAEIBAAAAAA==",
      "base64",
    ),
  );
  const fixtureManifest: ExtensionPackageManifestRecord = {
    extensionId: "fixture-umlaut",
    directoryName: "🧩️fixture-umlaut",
    label: { native: { en: "Fixture", de: "Beispiel" }, reuse: { en: "Fixture", de: "Beispiel" } },
    version: "1.2.3",
    extends: "s",
    capabilities: ["read"],
    dependencies: [{ pluginId: "s", version: "=1.0.0" }],
    topicContributions: [],
    contributions: [],
    packageFormat: 1,
  };
  const fixtureWasm = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
  const fixtureInput = extensionPackageFixtureV1({ manifest: fixtureManifest, componentWasm: fixtureWasm });
  const fixtureAsset = new TextEncoder().encode("Grüezi 🌍️\n");

  describe("authored extension installation identity", () => {
    it("retains the declared physical name independently of the public extension ID", async () => {
      const root = mkdtempSync(join(tmpdir(), "semio-authored-install-"));
      const writes: string[] = [];
      try {
        const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async (input) => {
          writes.push(input.outDir);
          writeFileSync(join(input.outDir, "module.js"), "export {};");
          return { moduleUrl: `${input.moduleDirectoryUrl}/module.js` };
        } });
        const packed = packExtensionPackage(fixtureInput);
        const installed = await store.installFromBytes(packed);
        expect(installed).toEqual((await store.listInstalled())[0]);
        expect(installed).toMatchObject({ extensionId: fixtureManifest.extensionId, directoryName: fixtureManifest.directoryName, label: fixtureManifest.label, version: fixtureManifest.version, extends: fixtureManifest.extends, packageHash: extensionPackageContentHash(packed) });
        expect(writes).toHaveLength(1);
        const generation = join(root, installed.moduleUrl.slice(MODULE_EXTENSION_ROUTE.length + 1), "..");
        expect(writes[0]).toContain(join(root, "📦️packages", ".staging-"));
        expect([existsSync(generation), existsSync(writes[0]!)]).toEqual([true, false]);
        const first=(await store.listInstalled())[0];if(!first)throw Error("Installed fixture row required");expect(first.directoryName).toBe(fixtureManifest.directoryName);
        expect(existsSync(join(root, fixtureManifest.extensionId))).toBe(false);
        const collision = { ...fixtureManifest, extensionId: "other-id", directoryName: "🧩️another" };
        await expect(store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest: collision, componentWasm: fixtureWasm })))).rejects.toThrow(/sibling emoji/);
        expect(writes).toHaveLength(1);
        await store.uninstall(fixtureManifest.extensionId);
        expect(await store.listInstalled()).toEqual([]);
        expect(existsSync(generation)).toBe(true);
      } finally { rmSync(root, { recursive: true, force: true }); }
    });

    it("matches the language-neutral installed-record schema", async () => {
      const { default: Ajv } = await import("ajv");
      const schema = JSON.parse(readFileSync(new URL("./🧬️schema/🔣️.json", source.url), "utf8"));
      const fixture = JSON.parse(readFileSync(new URL("./🧪️tests/🧫️fixtures/🔣️.json", source.url), "utf8"));
      const validate = new Ajv({ strict: true }).addSchema(labelSchema).compile(schema);
      expect(validate(fixture)).toBe(true);
      expect(validate({ ...fixture, label: "Fixture" })).toBe(false);
      expect(validate({ ...fixture, label: { ...fixture.label, native: { en: "Fixture" } } })).toBe(false);
    });

    it("agrees with JSON Schema and independent emoji identity checks", async () => {
      const { default: Ajv } = await import("ajv");
      const emojiRegex = (await import("emoji-regex")).default;
      const { parseInstallationDirectoryV1, installationDirectoryEmoji, installationDirectoryCollision } = await import("@semio-tech/framework/identity/installation");
      const validate = new Ajv({ strict: true }).compile({ type: "string", pattern: "^(?=.*[^\\x00-\\x7F]).+$" });
      const cases = { validDirectories: ["🧩️fixture", "🧪️probe"], invalidDirectories: ["fixture", ""] };
      for (const name of [...cases.validDirectories, ...cases.invalidDirectories]) {
        const valid = cases.validDirectories.includes(name);
        expect(validate(name), name).toBe(valid);
        if(valid){const match=[...name.replaceAll("\uFE0F", "").matchAll(emojiRegex())][0];if(!match)throw Error("Fixture emoji oracle match required");expect(installationDirectoryEmoji(name)).toBe(match[0]);}
        else expect(() => installationDirectoryEmoji(name)).toThrow();
      }
      expect(installationDirectoryCollision(parseInstallationDirectoryV1("🧩️another"), ["🧩️fixture"])).toBe("🧩️fixture");
    });

    it("requires the ordered, exact package dependency pins", async () => {
      const { default: Ajv } = await import("ajv");
      const validate = new Ajv({ strict: true }).addSchema(labelSchema).compile(packageManifestSchema);
      expect(validate(fixtureManifest)).toBe(true);
      for (const dependencies of [[], [{ pluginId: "s", version: "^1.0.0" }]]) {
        const manifest = { ...fixtureManifest, dependencies };
        expect(validate(manifest)).toBe(false);
        expect(() => packExtensionPackage({ ...fixtureInput, manifest })).toThrow(/dependency/);
      }
      const manifest = { ...fixtureManifest, dependencies: [{ pluginId: "other", version: "=1.0.0" }] };
      expect(validate(manifest)).toBe(true);
      expect(() => packExtensionPackage({ ...fixtureInput, manifest })).toThrow(/declared host first/);
    });
  });

  describe("extension package ZIP ownership", () => {
    it("decodes the pinned fflate UTF-8/DEFLATE fixture and preserves its hash", () => {
      expect(extensionPackageContentHash(legacyFflateZip)).toBe("43675c79f03ba52f45cc57eecabee2a9334e93957128e7975a2979528d14efa9");
      const decoded = decodeOwnedZip(legacyFflateZip);
      expect(decodePackValue(decoded.get(EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI)!)).toMatchObject({ extensionId: "fixture.ümlaut", version: fixtureManifest.version });
      expect(decoded.get(EXTENSION_COMPONENT_FILE)).toEqual(fixtureWasm);
      expect(decoded.get("assets/icons/🧩️.txt")).toEqual(fixtureAsset);
      expect(() => unpackExtensionPackage(wrapExtensionPackageEnvelope(legacyFflateZip))).toThrow(/Installation directory/);
    });

    it("encodes deterministic synchronous packages with UTF-8 asset names", () => {
      const input = { ...fixtureInput, assets: new Map([["icons/🧩️.txt", fixtureAsset]]) };
      const first = packExtensionPackage(input);
      const second = packExtensionPackage(input);
      expect(first).toEqual(second);
      const unpacked = unpackExtensionPackage(first);
      expect(unpacked.packageHash).toBe(extensionPackageContentHash(first));
      expect(unpacked.manifest).toMatchObject({ extensionId: fixtureManifest.extensionId, label: fixtureManifest.label, version: fixtureManifest.version });
      expect(unpacked.wasmBytes).toEqual(fixtureWasm);
      expect(unpacked.assets.get("icons/🧩️.txt")).toEqual(fixtureAsset);
    });

    it("rejects missing compiler evidence before any materializer", async () => {
      const packed = packExtensionPackage(fixtureInput);
      const zipStart = 12 + new TextEncoder().encode(EXTENSION_PACKAGE_ENVELOPE_TOKEN).length;
      const root = mkdtempSync(join(tmpdir(), "semio-missing-evidence-"));
      let calls = 0;
      try {
        const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async input => { calls++; return { moduleUrl: input.moduleDirectoryUrl + "/module.js" }; } });
        for (const missing of [["🛂️.descriptor.semio"], ["🧾️receipt.json"], ["🛂️.descriptor.semio", "🧾️receipt.json"]]) {
          const entries = decodeOwnedZip(packed.slice(zipStart));
          for (const name of missing) entries.delete(name);
          const raw = wrapExtensionPackageEnvelope(Dep1.encodeOwnedZip(entries));
          expect(() => unpackExtensionPackage(raw)).toThrow("Incomplete extension compiler evidence");
          await expect(store.installFromBytes(raw)).rejects.toThrow("Incomplete extension compiler evidence");
        }
        expect(calls).toBe(0);
      } finally { rmSync(root, { recursive: true, force: true }); }
    });

    it("rejects an entry whose declared expansion exceeds the owned bound", () => {
      const packed = packExtensionPackage(fixtureInput);
      const zipStart = 12 + new TextEncoder().encode(EXTENSION_PACKAGE_ENVELOPE_TOKEN).length;
      const corrupted = packed.slice(zipStart);
      const data = new DataView(corrupted.buffer, corrupted.byteOffset, corrupted.byteLength);
      const end = corrupted.length - 22;
      const central = data.getUint32(end + 16, true);
      data.setUint32(central + 24, 256 * 1024 * 1024 + 1, true);
      expect(() => unpackExtensionPackage(wrapExtensionPackageEnvelope(corrupted))).toThrow("decoded size limit");
    });
  });

  type RouteMiddleware = (req: RouteRequest, res: RouteResponse, next: () => void) => void | Promise<void>;
  type RouteRequest = { readonly url: string; readonly method: string; readonly headers: Record<string, string>; on: (event: string, listener: () => void) => void };
  type RouteResponse = { statusCode: number; readonly headers: Map<string, string>; readonly chunks: string[]; ended: boolean; setHeader: (name: string, value: string) => void; write: (chunk: string) => boolean; end: (chunk?: string) => void; on: () => void; once: () => void; emit: () => boolean };
  type RoutePlugin = { readonly name: string; closeBundle?: () => void; readonly enforce?: "pre" | "post"; readonly apply?: string; configureServer?: (server: { middlewares: { use: (handler: RouteMiddleware) => void } }) => void };

  /** 🧭️ Vite's own plugin order (`sortUserPlugins`): `pre`, then unmarked, then `post`, each in declaration order. */
  const viteServeOrder = (plugins: readonly RoutePlugin[]): RoutePlugin[] => [...plugins.filter((plugin) => plugin.enforce === "pre"), ...plugins.filter((plugin) => plugin.enforce === undefined), ...plugins.filter((plugin) => plugin.enforce === "post")].filter((plugin) => plugin.apply !== "build");

  const answer = async (plugins: readonly RoutePlugin[], url: string, method = "GET"): Promise<RouteResponse & { readonly passedThrough: boolean }> => {
    const handlers: RouteMiddleware[] = [];
    for (const plugin of viteServeOrder(plugins)) plugin.configureServer?.({ middlewares: { use: (handler) => handlers.push(handler) } });
    const headers = new Map<string, string>();
    const res: RouteResponse = { statusCode: 200, headers, chunks: [], ended: false, setHeader: (name, value) => void headers.set(name.toLowerCase(), value), write: (chunk) => (res.chunks.push(chunk), true), end: (chunk) => { if (chunk) res.chunks.push(chunk); res.ended = true; }, on: () => {}, once: () => {}, emit: () => false };
    const req: RouteRequest = { url, method, headers: {}, on: () => {} };
    let index = 0;
    let passedThrough = false;
    const next = (): void => {
      const handler = handlers[index++];
      if (handler === undefined) {
        passedThrough = true;
        return;
      }
      void handler(req, res, next);
    };
    next();
    for (let tick = 0; tick < 50 && !res.ended && !res.chunks.some((chunk) => chunk.startsWith("data:")) && !passedThrough; tick += 1) await new Promise((resolve) => setTimeout(resolve, 10));
    return Object.assign(res, { passedThrough });
  };

  /** 🔌️ LAW: the dev serve mounts the install root statically on the store's own route and lists the store first. The
   * static mount answers 404 for every path its root lacks, so the store must be `pre` too — unmarked, vite put it after the
   * mount and every request to the store's own endpoint was a 404 (ticket 26/09/23 U5, measured on :6580). Real plugins,
   * vite's ordering rule, one request through the resulting middleware chain. */
  describe("extension store route precedence", () => {
    const devStreams = async () => ((await import(new URL("../../../🧑‍💻dev/🔌️vite-plugins/🔀️stream-mux-server/🟦️.ts", source.url).href)) as typeof import("@semio-tech/framework-os-dev/vite-plugins/stream-mux-server")).devStreamMuxServer;

    it("answers its install endpoint before the static extension mount, which still 404s a missing module file", async () => {
      const { staticDirVitePlugin } = (await import(new URL("../../../../../../🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts", source.url).href)) as { staticDirVitePlugin: (repoRoot: string, spec: { readonly kind: "static-dir"; readonly route: string; readonly root: string }) => RoutePlugin[] };
      const root = mkdtempSync(join(tmpdir(), "semio-extension-route-"));
      try {
        const store = semioExtensionStoreVitePlugin({ installRoot: root, repoRoot: root, streams: await devStreams() }) as RoutePlugin;
        expect(store.enforce).toBe("pre");
        const mount = staticDirVitePlugin(root, { kind: "static-dir", route: MODULE_EXTENSION_ROUTE, root: "." });
        const listed = await answer([store, ...mount], EXTENSION_INSTALL_PATH);
        expect(listed.statusCode).toBe(200);
        expect(JSON.parse(listed.chunks.join(""))).toEqual([]);
        const missing = await answer([store, ...mount], `${MODULE_EXTENSION_ROUTE}/🧩️absent/module.js`);
        expect(missing.statusCode).toBe(404);
        const unmarked = await answer([{ ...store, enforce: undefined }, ...mount], EXTENSION_INSTALL_PATH);
        expect(unmarked.statusCode, "the defect this law pins: an unmarked store is shadowed by the pre static mount").toBe(404);
      } finally {
        rmSync(root, { recursive: true, force: true });
      }
    });

    it("publishes installed extensions on the dev stream channel, not as an HTTP response held open", async () => {
      const devStreamMuxServer = await devStreams();
      const { DEV_STREAM_ROUTES } = (await import("@semio-tech/framework-os")) as typeof import("@semio-tech/framework-os");
      const root = mkdtempSync(join(tmpdir(), "semio-extension-stream-"));
      try {
        const httpServer = { on: () => undefined, once: () => undefined };
        const store = semioExtensionStoreVitePlugin({ installRoot: root, repoRoot: root, streams: devStreamMuxServer }) as RoutePlugin & { configureServer: (server: { middlewares: { use: (handler: RouteMiddleware) => void }; httpServer: typeof httpServer }) => void };
        const handlers: RouteMiddleware[] = [];
        store.configureServer({ middlewares: { use: (handler) => handlers.push(handler) }, httpServer });
        const sent: string[] = [];
        const connection = devStreamMuxServer(httpServer).connect({ send: (frame) => sent.push(frame), bufferedAmount: () => 0, close: () => undefined });
        connection.receive(JSON.stringify({ kind: "open", stream: 1, route: DEV_STREAM_ROUTES.extensionModules, key: "", resume: null, credit: 4 }));
        for (let tick = 0; tick < 20 && sent.length < 3; tick += 1) await new Promise((resolve) => setTimeout(resolve, 5));
        expect(sent.map((frame) => JSON.parse(frame).kind)).toEqual(["hello", "opened", "data"]);
        expect(JSON.parse(sent[2]!).data).toEqual({ kind: "snapshot", extensions: [], epoch: expect.stringMatching(/^[0-9a-f]{32}$/), revision: 0 });
        const watched = await answer([store], `${MODULE_EXTENSION_ROUTE}/watch`);
        expect(watched.passedThrough).toBe(true);
        connection.closed();
      } finally {
        rmSync(root, { recursive: true, force: true });
      }
    });

    it("streams verified immutable descriptor tags and dependency pins", async () => {
      const devStreamMuxServer = await devStreams();
      const { DEV_STREAM_ROUTES } = await import("@semio-tech/framework-os");
      const root = mkdtempSync(join(tmpdir(), "semio-extension-metadata-"));
      let plugin: RoutePlugin | undefined;
      try {
        const materializer = async (input: { readonly outDir: string; readonly moduleDirectoryUrl: string }) => {
          writeFileSync(join(input.outDir, "module.js"), "export {};");
          return { moduleUrl: input.moduleDirectoryUrl + "/module.js" };
        };
        const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer });
        const installed = await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest: fixtureManifest, tags: ["tools", "viewers"] })));
        const server = { on: () => undefined, once: () => undefined };
        const configured = semioExtensionStoreVitePlugin({ installRoot: root, repoRoot: root, materializer, streams: devStreamMuxServer }) as RoutePlugin & { configureServer: (server: { middlewares: { use: (handler: RouteMiddleware) => void }; httpServer: { on: () => void; once: () => void } }) => void };
        plugin = configured;
        configured.configureServer({ middlewares: { use: () => {} }, httpServer: server });
        const sent: string[] = [];
        const connection = devStreamMuxServer(server).connect({ send: frame => sent.push(frame), bufferedAmount: () => 0, close: () => {} });
        connection.receive(JSON.stringify({ kind: "open", stream: 1, route: DEV_STREAM_ROUTES.extensionModules, key: "", resume: null, credit: 4 }));
        for (let tick = 0; tick < 50 && sent.length < 3; tick++) await new Promise(resolve => setTimeout(resolve, 5));
        const event = JSON.parse(sent[2]!).data;
        const { default: Ajv2020 } = await import("ajv/dist/2020");
        expect(new Ajv2020({ strict: true }).compile(snapshotSchema)(event)).toBe(true);
        expect(event.extensions).toEqual([{ ...installed, tags: ["tools", "viewers"], dependencies: fixtureManifest.dependencies }]);
        connection.closed();
      } finally { plugin?.closeBundle?.(); rmSync(root, { recursive: true, force: true }); }
    });

    it("lists the complete record and uninstalls through the same canonical endpoint", async () => {
      const root = mkdtempSync(join(tmpdir(), "semio-extension-route-ledger-"));
      let plugin: RoutePlugin | undefined;
      try {
        const materializer = async (input: { readonly outDir: string; readonly moduleDirectoryUrl: string }) => {
          writeFileSync(join(input.outDir, "module.js"), "export {};");
          return { moduleUrl: `${input.moduleDirectoryUrl}/module.js` };
        };
        const direct = createExtensionStore({ installRoot: root, repoRoot: root, materializer });
        const installed = await direct.installFromBytes(packExtensionPackage(fixtureInput));
        plugin = semioExtensionStoreVitePlugin({ installRoot: root, repoRoot: root, materializer, streams: await devStreams() }) as RoutePlugin;
        const listed = await answer([plugin], EXTENSION_INSTALL_PATH);
        expect(JSON.parse(listed.chunks.join(""))).toEqual([installed]);
        const authoritative = await answer([plugin], EXTENSION_INSTALL_PATH + "?roster=1");
        const roster = JSON.parse(authoritative.chunks.join(""));
        const { default: Ajv } = await import("ajv");
        expect(new Ajv({ strict: true }).addSchema(labelSchema).compile(rosterSchema)(roster)).toBe(true);
        expect(roster).toEqual({ storeId: expect.stringMatching(/^[0-9a-f]{32}$/), revision: 1, extensions: [installed] });
        const groups = JSON.parse((await answer([plugin], EXTENSION_INSTALL_PATH + "?groups=1")).chunks.join(""));
        expect(new Ajv({ strict: true }).addSchema(labelSchema).addSchema(rosterSchema).compile(groupsSchema)(groups)).toBe(true);
        expect(groups.roster).toEqual(roster);
        expect(groups.groups).toEqual([{ extensionId: installed.extensionId, packageHash: installed.packageHash, tags: fixtureInput.manifest ? JSON.parse(new TextDecoder().decode(fixtureInput.descriptor)).manifest.tags : [], dependencies: fixtureManifest.dependencies }]);
        expect(groups.failures).toEqual([]);
        const descriptorPath = join(root, "📦️packages", installed.directoryName, installed.packageHash, "🔣️.json");
        writeFileSync(descriptorPath, "{}");
        const damaged = JSON.parse((await answer([plugin], EXTENSION_INSTALL_PATH + "?groups=1")).chunks.join(""));
        expect(damaged.roster).toEqual(roster);
        expect(damaged.groups).toEqual([]);
        expect(damaged.failures).toEqual([{ extensionId: installed.extensionId, packageHash: installed.packageHash, error: expect.any(String) }]);
        rmSync(descriptorPath);
        const missing = JSON.parse((await answer([plugin], EXTENSION_INSTALL_PATH + "?groups=1")).chunks.join(""));
        expect(missing.roster).toEqual(roster);
        expect(missing.failures).toEqual([{ extensionId: installed.extensionId, packageHash: installed.packageHash, error: expect.any(String) }]);
        expect((await answer([plugin], EXTENSION_INSTALL_PATH + "?roster=1")).statusCode).toBe(400);
        writeFileSync(descriptorPath, fixtureInput.descriptor);
        const removed = await answer([plugin], `${EXTENSION_INSTALL_PATH}?extensionId=${encodeURIComponent(installed.extensionId)}`, "DELETE");
        expect(JSON.parse(removed.chunks.join(""))).toEqual({ extensionId: installed.extensionId });
        expect(await direct.listInstalled()).toEqual([]);
        const retained = await answer([plugin], installed.moduleUrl);
        expect(retained.passedThrough).toBe(true);
        const absent = await answer([plugin], installed.moduleUrl.replace(installed.packageHash, "0".repeat(64)));
        expect([absent.statusCode, absent.headers.get("cache-control")]).toEqual([404, "no-store"]);
        const pointer = await answer([plugin], installed.moduleUrl.replace(`${installed.packageHash}/module.js`, "📥️install.json"));
        expect(pointer.statusCode).toBe(404);
      } finally {
        plugin?.closeBundle?.();
        rmSync(root, { recursive: true, force: true });
      }
    });
  });

}

const moduleUnderTestUrl = pathToFileURL(resolve(import.meta.dirname, "../../📥️installation/🟦️.ts")).href;
const moduleUnderTestDirectory = resolve(import.meta.dirname, "../../📥️installation");
const vitestApi = await import("vitest");
await registerTests1(vitestApi, { EXTENSION_COMPONENT_FILE: ModuleUnderTest.EXTENSION_COMPONENT_FILE, EXTENSION_INSTALL_PATH: ModuleUnderTest.EXTENSION_INSTALL_PATH, EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI: ModuleUnderTest.EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI, EXTENSION_PACKAGE_ENVELOPE_TOKEN: ModuleUnderTest.EXTENSION_PACKAGE_ENVELOPE_TOKEN, MODULE_EXTENSION_ROUTE: Dep0.MODULE_EXTENSION_ROUTE, createExtensionStore: ModuleUnderTest.createExtensionStore, semioExtensionStoreVitePlugin: ModuleUnderTest.semioExtensionStoreVitePlugin, decodeOwnedZip: Dep1.decodeOwnedZip, decodePackValue: Dep2.decodePackValue, existsSync: Dep3.existsSync, extensionPackageContentHash: ModuleUnderTest.extensionPackageContentHash, installationDirectoryCollision: Dep4.installationDirectoryCollision, installationDirectoryEmoji: Dep4.installationDirectoryEmoji, join: Dep5.join, mkdtempSync: Dep3.mkdtempSync, packExtensionPackage: ModuleUnderTest.packExtensionPackage, readFileSync: Dep3.readFileSync, rmSync: Dep3.rmSync, tmpdir: Dep6.tmpdir, unpackExtensionPackage: ModuleUnderTest.unpackExtensionPackage, wrapExtensionPackageEnvelope: ModuleUnderTest.wrapExtensionPackageEnvelope }, { directory: moduleUnderTestDirectory, url: moduleUnderTestUrl });
