import assert from "node:assert/strict";
import { basename, join, resolve } from "node:path";
import { expect as playwrightExpect } from "@playwright/test";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { runtimeBundleV1 } from "../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🔬️source/🟦️.ts";

const expect = playwrightExpect.configure({ timeout: 15_000 });
const workspace = resolve(import.meta.dirname, "../../../../../../..");
const installPath = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts");
const stubs = new Map([
  ["lifecycle-state", "export const usePluginLifecycleState = ({core}) => core.fixture; export { usePluginInstallCallbacks } from " + JSON.stringify(installPath) + ";"],
  ["on-demand", "export const useOnDemandActivation = () => ({});"],
  ["theme", "export const useThemeAndDriverState = ({core}) => ({...core.fixture, loadedPlugins: core.fixture.loadedPluginsRef.current, uiLocale: 'en'}); export const useThemeSaveAndSettingsHostRef = () => ({});"],
  ["settings", "export const useSettingsHost = () => ({frameworkSettingsTab: {children: []}}); export const useExtensionsAndTaskManager = () => ({});"],
]);
const replacements = [
  ["🚀️plugin-lifecycle/🟦️.ts", "./🧱️lifecycle-state-and-install/🟦️.ts", "lifecycle-state"],
  ["🚀️plugin-lifecycle/🟦️.ts", "./⏳️on-demand-activation/🟦️.ts", "on-demand"],
  ["🎨️theme-driver-settings/🟦️.tsx", "./🎨️theme-and-driver-state/🟦️.tsx", "theme"],
  ["🎨️theme-driver-settings/🟦️.tsx", "./🛍️settings-and-marketplace-hosts/🟦️.tsx", "settings"],
];
const bundle = await runtimeBundleV1({
  root: workspace, entrypoints: [join(import.meta.dirname, "react-browser-group-fixture.tsx")],
  target: "browser", format: "esm", naming: "[name].[ext]",
  external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
  define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" },
  plugins: [{ name: "fixture-ports", setup(builder) {
    builder.onResolve({ filter: /^\./ }, args => {
      const row = replacements.find(([importer, specifier]) => args.importer.replaceAll("\\", "/").endsWith(importer!) && args.path === specifier);
      if (row) return { path: row[2]!, namespace: "fixture-ports" };
    });
    builder.onLoad({ filter: /.*/, namespace: "fixture-ports" }, args => ({ contents: stubs.get(args.path)!, loader: "js" }));
  } }],
});
assert(bundle.success, bundle.logs.map(row => row.message).join("\n"));
const files = new Map(await Promise.all(bundle.outputs.map(async output => ["/" + basename(output.path), await output.text()] as const)));
const scriptPath = [...files.keys()].find(path => path.endsWith(".js"));
assert(scriptPath);
const assets = [...files.keys()].filter(path => path.endsWith(".css")).map(path => '<link rel="stylesheet" href="' + path + '">').join("");
const rows = [
  ["animate", ["video"]],
  ["stdio", ["stdio"]],
  ["stdio-cad", ["stdio", "3d-artifacts"]],
  ["stdio-office", ["stdio", "spreadsheets"]],
  ["stdio-semio", ["stdio", "semio-artifacts"]],
  ["stdio-video", ["stdio", "video"]],
  ["branch-incomplete", ["branch-test"]],
  ["branch-healthy", ["branch-test"]],
  ["withdrawable", ["withdrawable-test"]],
] as const;
let videoVersion = "1.0.0";
let animateOverride: string | undefined;
const beforeSecondAcquire = Promise.withResolvers<void>();
let officeVersion = "1.0.0";
let officeTagged = true;
let showOffice = true;
let officeBuild = 9;
let showNewVideo = false;
let showWithdrawable = true;
const withdrawableImport = Promise.withResolvers<void>();
let removeNewVideoTag = false;
let catalogReads = 0;
const fetched: string[] = [];
let finishCancelledImport!: () => void;
const cancelledImport = new Promise<void>(resolve => { finishCancelledImport = resolve; });
const supersededImport = Promise.withResolvers<void>();
const staleListingImport = Promise.withResolvers<void>();
const unrelatedRemovalImport = Promise.withResolvers<void>();
const changedTagImport = Promise.withResolvers<void>();
const selectedRemovalImport = Promise.withResolvers<void>();
const returnedOfficeImport = Promise.withResolvers<void>();
const rebuiltOfficeImport = Promise.withResolvers<void>();
let heldCatalog: Promise<void> | undefined;
const catalog = () => (showNewVideo ? [...rows, ["video-live", ["video"]] as const] : rows).filter(([pluginId]) => (pluginId !== "withdrawable" || showWithdrawable) && (pluginId !== "stdio-office" || showOffice)).map(([pluginId, tags]) => {
  const version = pluginId === "animate" && animateOverride ? animateOverride : pluginId === "stdio-office" ? officeVersion : tags.some(tag => tag === "video") ? videoVersion : "1.0.0";
  const dependencies = pluginId.startsWith("stdio-") ? [{ pluginId: "stdio", version: "=1.0.0" }]
    : pluginId === "branch-incomplete" ? [{ pluginId: "branch-missing", version: "=1.0.0" }] : [];
  return { pluginId, version, ...(pluginId === "stdio-office" && version === "9.0.0" ? { sourceRebuiltAt: officeBuild } : {}), tags: (pluginId === "video-live" && removeNewVideoTag) || (pluginId === "stdio-office" && !officeTagged) ? [] : tags, dependencies, moduleUrl: "/fixture/modules/" + pluginId + "/" + version + "/plugin.mjs" };
});
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const path = new URL(request.url).pathname;
  if (path === "/") return new Response('<!doctype html><meta charset="utf-8">' + assets + '<div id="root"></div><script type="module" src="' + scriptPath + '"></script>', { headers: { "Content-Type": "text/html" } });
  if (files.has(path)) return new Response(files.get(path), { headers: { "Content-Type": path.endsWith(".css") ? "text/css" : "text/javascript" } });
  if (path === "/fixture/catalog") {
    catalogReads++;
    if (heldCatalog) await heldCatalog;
    return Response.json(catalog(), { headers: { "Cache-Control": "no-store" } });
  }
  const entry = catalog().find(row => row.moduleUrl.replace(/plugin\.mjs$/, "🔣️.json") === decodeURIComponent(path));
  if (!entry) return new Response(null, { status: 404 });
  fetched.push(entry.pluginId + "@" + entry.version);
  if (entry.version === "9.0.0" && entry.pluginId === "animate") await beforeSecondAcquire.promise;
  else if (entry.pluginId === "withdrawable") await withdrawableImport.promise;
  else if (entry.version === "3.0.0" && entry.pluginId === "stdio-video") await cancelledImport;
  else if (entry.version === "4.0.0" && entry.pluginId === "stdio-video") await supersededImport.promise;
  else if (entry.version === "7.0.0" && entry.pluginId === "stdio-video") await staleListingImport.promise;
  else if (entry.pluginId === "stdio-office" && entry.version === "4.0.0") await unrelatedRemovalImport.promise;
  else if (entry.pluginId === "stdio-office" && entry.version === "5.0.0") await changedTagImport.promise;
  else if (entry.pluginId === "stdio-office" && entry.version === "6.0.0") await selectedRemovalImport.promise;
  else if (entry.pluginId === "stdio-office" && entry.version === "8.0.0") await returnedOfficeImport.promise;
  else if (entry.pluginId === "stdio-office" && entry.version === "9.0.0") await rebuiltOfficeImport.promise;
  else await Bun.sleep(125);
  const omitTags = entry.pluginId === "stdio-office" && entry.version === "7.0.0";
  return Response.json({ manifest: { pluginId: entry.pluginId, version: entry.version, ...(omitTags ? {} : { tags: entry.tags }), dependencies: entry.dependencies, apps: [], examples: [] } });
}});
try {
  const executablePath = Bun.argv.find(arg => arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
  const browser = await launchChromium({ executablePath, timeout: 10_000 });
  try {
    const page = await browser.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(server.url.href, { timeout: 10_000 });
    const text = page.getByRole("textbox", { name: "Retained document text" });
    const resident = page.getByLabel("Resident plugin modules");
    try {
      await text.fill("kept across plugin changes", { timeout: 6_000 });
    } catch (error) { throw new Error(errors.join("\n") || String(error)); }
    const group = (tag: string) => page.getByRole("region", { name: tag, exact: true });
    const action = (tag: string, verb: string) => group(tag).getByRole("button", { name: verb + " · " + tag, exact: true });
    const status = (tag: string) => group(tag).getByRole("status");
    const sourceEntry = (id: string) => page.evaluate(pluginId => Reflect.get(window, "reactPluginGroupFixture").sourceEntry(pluginId), id);
    const refreshState = () => page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").refreshState());
    let navigations = 0;
    page.on("framenavigated", frame => { if (frame === page.mainFrame()) navigations++; });
    await page.getByRole("button", { name: "Refresh groups", exact: true }).click();
    for (const tag of ["stdio", "spreadsheets", "video", "semio-artifacts", "3d-artifacts"]) await expect(action(tag, "Load")).toBeVisible();
    assert.deepEqual(fetched, []);
    await action("spreadsheets", "Load").click();
    await expect(resident).toHaveText("stdio-office@1.0.0, stdio@1.0.0");
    assert.deepEqual(fetched, ["stdio@1.0.0", "stdio-office@1.0.0"]);
    await action("video", "Load").click();
    await expect(status("video")).toHaveText("video · Completed · 2 / 2");
    await expect(resident).toHaveText("animate@1.0.0, stdio-office@1.0.0, stdio-video@1.0.0, stdio@1.0.0");

    videoVersion = "2.0.0";
    await action("video", "Reload").click();
    await expect(status("video")).toHaveText(/^Updating video · /);
    await expect(status("video")).toHaveText("video · Completed · 2 / 2");
    const updated = "animate@2.0.0, stdio-office@1.0.0, stdio-video@2.0.0, stdio@1.0.0";
    await expect(resident).toHaveText(updated);
    const commit = await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").replacements);
    assert.deepEqual(commit, [updated.split(", ")]);
    const registryEntry = (id: string) => page.evaluate(pluginId => Reflect.get(window, "reactPluginGroupFixture").registryEntry(pluginId), id);
    assert.match(await registryEntry("animate"), /\/animate\/2\.0\.0\/plugin\.mjs$/u);
    assert.match(await registryEntry("stdio-video"), /\/stdio-video\/2\.0\.0\/plugin\.mjs$/u);

    videoVersion = "3.0.0";
    await action("video", "Reload").click();
    await expect(status("video")).toHaveText("Updating video · 1 / 3");
    await action("video", "Cancel").click();
    finishCancelledImport();
    await expect(status("video")).toHaveText(/^video · Cancelled · /);
    await expect(resident).toHaveText(updated);
    assert.deepEqual(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").replacements), commit);
    assert.match(await registryEntry("animate"), /\/animate\/2\.0\.0\/plugin\.mjs$/u);
    assert.match(await registryEntry("stdio-video"), /\/stdio-video\/2\.0\.0\/plugin\.mjs$/u);

    videoVersion = "4.0.0";
    await action("video", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-video@4.0.0")).toBe(true);
    const listing = Promise.withResolvers<void>();
    heldCatalog = listing.promise;
    const beforeAnnouncement = catalogReads;
    try {
      videoVersion = "5.0.0";
      await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-video", rebuiltAt: 5, moduleUrl: "/fixture/modules/stdio-video/5.0.0/plugin.mjs" }]));
      await expect.poll(() => catalogReads).toBeGreaterThan(beforeAnnouncement);
      supersededImport.resolve();
      await expect(status("video")).toHaveText(/^video · Refused · /);
      await expect(resident).toHaveText(updated);
      assert.deepEqual(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").replacements), commit);
      assert.match(await registryEntry("stdio-video"), /\/stdio-video\/2\.0\.0\/plugin\.mjs$/u);
    } finally {
      videoVersion = "2.0.0";
      heldCatalog = undefined;
      listing.resolve();
      supersededImport.resolve();
    }

    const restoredReads = catalogReads;
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-video", rebuiltAt: 6, moduleUrl: "/fixture/modules/stdio-video/2.0.0/plugin.mjs" }]));
    await expect.poll(() => catalogReads).toBeGreaterThan(restoredReads);
    await expect.poll(refreshState).toBe("complete");
    await expect.poll(async () => (await sourceEntry("stdio-video"))?.version).toBe("2.0.0");
    videoVersion = "7.0.0";
    await action("video", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-video@7.0.0"), { message: "Stage the video candidate before a newer announcement" }).toBe(true);
    const staleListing = Promise.withResolvers<void>();
    heldCatalog = staleListing.promise;
    videoVersion = "2.0.0";
    try {
      await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-video", rebuiltAt: 8, moduleUrl: "/fixture/modules/stdio-video/8.0.0/plugin.mjs" }]));
      await expect.poll(refreshState).toBe("loading");
      heldCatalog = undefined;
      staleListing.resolve();
      await expect.poll(refreshState).toBe("complete");
      assert.equal((await sourceEntry("stdio-video"))?.version, "2.0.0");
      staleListingImport.resolve();
      await expect(status("video")).toHaveText(/^video · Refused · /);
      await expect(resident).toHaveText(updated);
    } finally {
      heldCatalog = undefined;
      staleListing.resolve();
      staleListingImport.resolve();
    }

    showNewVideo = true;
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").registerForeign());
    const readsBeforeAnnouncement = catalogReads;
    await page.evaluate(() => {
      const fixture = Reflect.get(window, "reactPluginGroupFixture");
      fixture.announce([
        { kind: "built", pluginId: "stdio-video", rebuiltAt: 9, moduleUrl: "/fixture/modules/stdio-video/2.0.0/plugin.mjs" },
        { kind: "snapshot", plugins: [{ pluginId: "video-live", rebuiltAt: 1 }] },
        { kind: "built", pluginId: "video-live", rebuiltAt: 2 },
        { kind: "built", pluginId: "video-live", rebuiltAt: 3 },
      ]);
    });
    await expect(group("video").getByText("video-live · Available", { exact: true })).toBeVisible();
    assert.equal(catalogReads, readsBeforeAnnouncement + 1);
    await action("video", "Reload").click();
    await expect(status("video")).toHaveText(/^video · Failed · /, { timeout: 5000 });
    await expect(resident).toHaveText(updated);
    assert.deepEqual(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").replacements), commit);
    assert.equal(await registryEntry("video-live"), "/fixture/foreign.mjs");
    assert.match(await registryEntry("animate"), /\/animate\/2\.0\.0\/plugin\.mjs$/u);
    assert.match(await registryEntry("stdio-video"), /\/stdio-video\/2\.0\.0\/plugin\.mjs$/u);
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").releaseForeign());
    await action("video", "Reload").click();
    await expect(status("video")).toHaveText("video · Completed · 3 / 3");
    await expect(resident).toHaveText(updated + ", video-live@2.0.0");
    assert.match(await registryEntry("video-live"), /\/video-live\/2\.0\.0\/plugin\.mjs$/u);
    assert.deepEqual(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").replacements), [...commit, [...updated.split(", "), "video-live@2.0.0"]]);

    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").holdDisposals(["animate", "stdio-video", "video-live"]));
    await action("video", "Unload").click();
    await expect(status("video")).toHaveText("video · Completed · 3 / 3");
    await expect(resident).toHaveText("stdio-office@1.0.0, stdio@1.0.0");
    await expect(text).toHaveValue("kept across plugin changes");
    const disposed = () => page.evaluate(() => [...Reflect.get(window, "reactPluginGroupFixture").disposed].sort());
    assert.deepEqual(await disposed(), ["animate@1.0.0", "animate@2.0.0", "stdio-video@1.0.0", "stdio-video@2.0.0"]);
    assert.equal(await registryEntry("animate"), null);
    assert.equal(await registryEntry("stdio-video"), null);
    assert.equal(await registryEntry("video-live"), null);
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").resumeDisposal());
    await expect.poll(disposed).toEqual(["animate@1.0.0", "animate@2.0.0", "animate@2.0.0", "stdio-video@1.0.0", "stdio-video@2.0.0", "stdio-video@2.0.0", "video-live@2.0.0"]);
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/1\.0\.0\/plugin\.mjs$/u);
    assert.match(await registryEntry("stdio"), /\/stdio\/1\.0\.0\/plugin\.mjs$/u);
    await expect(group("video").getByText("video-live · Available", { exact: true })).toBeVisible();
    removeNewVideoTag = true;
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "video-live", rebuiltAt: 4 }]));
    await expect(group("video").getByText("video-live · Available", { exact: true })).toHaveCount(0);
    officeVersion = "2.0.0";
    assert.equal(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").reloadSingle("stdio-office")), "loaded");
    await expect(resident).toHaveText("stdio-office@2.0.0, stdio@1.0.0");
    await expect.poll(() => registryEntry("stdio-office")).toMatch(/\/stdio-office\/2\.0\.0\/plugin\.mjs$/u);
    officeVersion = "3.0.0";
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").startOpening("stdio-office"));
    const activeOffice = () => page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").activeWork("stdio-office"));
    assert.equal(await activeOffice(), true);
    const changeSpreadsheets = (operation: "reload" | "unload") => page.evaluate(op => Reflect.get(window, "reactPluginGroupFixture").changeGroup("spreadsheets", op), operation);
    const protectedReload = await changeSpreadsheets("reload");
    assert.equal(protectedReload.completed, 0);
    await expect(resident).toHaveText("stdio-office@2.0.0, stdio@1.0.0");
    const protectedUnload = await changeSpreadsheets("unload");
    assert.equal(protectedUnload.completed, 0);
    assert.equal(await activeOffice(), true);
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/2\.0\.0\/plugin\.mjs$/u);
    assert.match(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").settleOpening()), /fixture application opening refused/u);
    assert.equal(await activeOffice(), false);
    assert.equal((await changeSpreadsheets("reload")).completed, 1);
    await expect(resident).toHaveText("stdio-office@3.0.0, stdio@1.0.0");
    await action("branch-test", "Load").click();
    await expect(status("branch-test")).toHaveText("branch-test · Partially completed · 1 / 2 · branch-incomplete");
    await expect(resident).toHaveText("branch-healthy@1.0.0, stdio-office@3.0.0, stdio@1.0.0");
    assert.match(await registryEntry("branch-healthy"), /\/branch-healthy\/1\.0\.0\/plugin\.mjs$/u);
    assert.equal(await registryEntry("branch-incomplete"), null);
    assert.equal(fetched.includes("branch-incomplete@1.0.0"), false);
    await action("video", "Load").click();
    await expect(status("video")).toHaveText("video · Completed · 2 / 2");
    animateOverride = "9.0.0";
    await action("video", "Reload").click();
    await expect.poll(() => fetched.includes("animate@9.0.0")).toBe(true);
    videoVersion = "10.0.0";
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-video", rebuiltAt: 10, moduleUrl: "/fixture/modules/stdio-video/10.0.0/plugin.mjs" }]));
    await expect.poll(async () => (await sourceEntry("stdio-video"))?.version).toBe("10.0.0");
    beforeSecondAcquire.resolve();
    await expect(status("video")).toHaveText("video · Completed · 2 / 2");
    assert.match(await registryEntry("animate"), /\/animate\/9\.0\.0\/plugin\.mjs$/u);
    assert.match(await registryEntry("stdio-video"), /\/stdio-video\/10\.0\.0\/plugin\.mjs$/u);
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").holdOperation("stdio-video"));
    try {
      await action("video", "Unload").click();
      await expect(status("video")).toHaveText("Updating video · 1 / 2");
      assert.equal(await registryEntry("animate"), null);
      assert.match(await registryEntry("stdio-video"), /\/stdio-video\/10\.0\.0\/plugin\.mjs$/u);
    } finally { await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").releaseOperation()); }
    await expect(status("video")).toHaveText("video · Completed · 2 / 2");
    await expect(resident).toHaveText("branch-healthy@1.0.0, stdio-office@3.0.0, stdio@1.0.0");
    const withdraw = (pluginId: string) => page.evaluate(id => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "removed", pluginId: id }]), pluginId);
    officeVersion = "4.0.0";
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@4.0.0")).toBe(true);
    await withdraw("branch-healthy");
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.moduleUrl).toMatch(/\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    unrelatedRemovalImport.resolve();
    await expect(status("spreadsheets")).toHaveText("spreadsheets · Completed · 1 / 1");
    await expect.poll(() => registryEntry("stdio-office")).toMatch(/\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    officeVersion = "5.0.0";
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@5.0.0"), { message: "Stage the spreadsheet candidate before changing its listed tag" }).toBe(true);
    officeTagged = false;
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-office", rebuiltAt: 5 }]));
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.tags).toEqual([]);
    changedTagImport.resolve();
    await expect(status("spreadsheets")).toHaveText(/^spreadsheets · Refused · /);
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    officeVersion = "6.0.0";
    officeTagged = true;
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-office", rebuiltAt: 6 }]));
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.tags).toContain("spreadsheets");
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@6.0.0"), { message: "Stage the spreadsheet candidate before withdrawing its source" }).toBe(true);
    await withdraw("stdio-office");
    selectedRemovalImport.resolve();
    await expect(status("spreadsheets")).toHaveText(/^spreadsheets · Refused · /);
    await expect(resident).toHaveText("branch-healthy@1.0.0, stdio-office@4.0.0, stdio@1.0.0");
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    officeVersion = "7.0.0";
    await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-office", rebuiltAt: 7, moduleUrl: "/fixture/modules/stdio-office/7.0.0/plugin.mjs" }]));
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.tags).toContain("spreadsheets");
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@7.0.0"), { message: "Read a spreadsheet candidate whose manifest omits its tag" }).toBe(true);
    await expect(status("spreadsheets")).toHaveText(/^spreadsheets · Refused · /);
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    officeVersion = "8.0.0";
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@8.0.0")).toBe(true);
    showOffice = false;
    await withdraw("stdio-office");
    await expect.poll(() => sourceEntry("stdio-office")).toBeFalsy();
    showOffice = true;
    const returnedOfficeUrl = "/fixture/modules/stdio-office/8.0.0/plugin.mjs";
    await page.evaluate(moduleUrl => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-office", rebuiltAt: 8, moduleUrl }]), returnedOfficeUrl);
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.moduleUrl).toBe(returnedOfficeUrl);
    returnedOfficeImport.resolve();
    await expect(status("spreadsheets")).toHaveText(/^spreadsheets · Refused · /);
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/4\.0\.0\/plugin\.mjs$/u);
    await action("spreadsheets", "Reload").click();
    await expect(status("spreadsheets")).toHaveText("spreadsheets · Completed · 1 / 1");
    assert.equal(await registryEntry("stdio-office"), returnedOfficeUrl);
    officeVersion = "9.0.0";
    await action("spreadsheets", "Reload").click();
    await expect.poll(() => fetched.includes("stdio-office@9.0.0")).toBe(true);
    officeBuild = 10;
    await page.evaluate(rebuiltAt => Reflect.get(window, "reactPluginGroupFixture").announce([{ kind: "built", pluginId: "stdio-office", rebuiltAt }]), officeBuild);
    await expect.poll(async () => (await sourceEntry("stdio-office"))?.sourceRebuiltAt).toBe(10);
    rebuiltOfficeImport.resolve();
    await expect(status("spreadsheets")).toHaveText(/^spreadsheets · Refused · /);
    assert.equal(await registryEntry("stdio-office"), returnedOfficeUrl);
    await action("spreadsheets", "Reload").click();
    await expect(status("spreadsheets")).toHaveText("spreadsheets · Completed · 1 / 1");
    assert.match(await registryEntry("stdio-office"), /\/stdio-office\/9\.0\.0\/plugin\.mjs$/u);
    await action("3d-artifacts", "Unload").click();
    await expect(status("3d-artifacts")).toHaveText("3d-artifacts · Completed · 1 / 1");
    assert.equal(await page.evaluate(() => Reflect.get(window, "reactPluginGroupFixture").isSuppressed("stdio-cad")), true);
    assert.equal(fetched.includes("stdio-cad@1.0.0"), false);
    await expect(text).toHaveValue("kept across plugin changes");
    await action("withdrawable-test", "Load").click();
    await expect.poll(() => fetched.includes("withdrawable@1.0.0")).toBe(true);
    showWithdrawable = false;
    await withdraw("withdrawable");
    await expect.poll(() => sourceEntry("withdrawable")).toBeFalsy();
    await expect(group("withdrawable-test").getByText("withdrawable · Available", { exact: true })).toHaveCount(0);
    await expect(status("withdrawable-test")).toHaveText("Updating withdrawable-test · 0 / 1");
    await action("withdrawable-test", "Cancel").click();
    withdrawableImport.resolve();
    await expect(status("withdrawable-test")).toHaveText("withdrawable-test · Cancelled · 0 / 1 · withdrawable");
    for (const verb of ["Load", "Reload", "Unload", "Cancel"]) await expect(action("withdrawable-test", verb)).toHaveCount(0);
    assert.equal(await registryEntry("withdrawable"), null);
    assert.equal(navigations, 0);
    assert.deepEqual(errors, []);
    console.log("Chromium mounted the real React group settings and lifecycle and completed real descriptor loading and activation-registry swaps in one document");
  } finally { await browser.close(); }
} finally { beforeSecondAcquire.resolve(); finishCancelledImport(); staleListingImport.resolve(); unrelatedRemovalImport.resolve(); changedTagImport.resolve(); selectedRemovalImport.resolve(); returnedOfficeImport.resolve(); rebuiltOfficeImport.resolve(); withdrawableImport.resolve(); await server.stop(true); }
