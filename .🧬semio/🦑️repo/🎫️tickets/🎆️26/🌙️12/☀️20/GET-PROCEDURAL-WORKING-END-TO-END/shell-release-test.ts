/** 🧪️ The `shell-release` patches apply to the release copy, the patched modules parse, the capture-skew repairs are in place (the full type check is `host-consistency.ts`) and the graph failure store behaves as `shell-release-test.json` says: `bun shell-release-test.ts [copy]` or `node shell-release-test.ts [copy]`. */
import { deepStrictEqual as equal } from "node:assert";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { buildSync, transformSync } from "esbuild";
import { overlayPatches } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts";
import fixture from "./shell-release-test.json" with { type: "json" };

const live = resolve(import.meta.dirname, "../../../../../../..");
const overlay = mkdtempSync(join(tmpdir(), "semio-shell-release-"));
try {
  const files = overlayPatches({ judged: process.argv[2] ?? "/Users/ueli/.l/3f08/c/f58975f9e9af", live, patches: join(import.meta.dirname, "shell-release"), overlay });
  for (const path of files) transformSync(readFileSync(join(overlay, path), "utf8"), { loader: path.endsWith(".tsx") ? "tsx" : path.endsWith(".json") ? "json" : "ts" });
  const patched = (file: string) => join(overlay, files.find((path) => path.endsWith(file))!);
  const load = (file: string) => import(pathToFileURL(patched(file)).href);
  const store = await load("🧯️failure/🟦️.ts");
  let changes = 0;
  const unsubscribe = store.subscribeGraphFailures(() => (changes += 1));
  const failure = { kind: "extension", id: "flow-extension-brep", code: "extension.missing" };
  store.reportGraphFailure(failure);
  store.reportGraphFailure(failure);
  equal([store.graphFailures().failures, changes], [[failure], 1]);
  store.resolveGraphFailure("extension", "flow-extension-math");
  equal(changes, 1);
  store.retryGraphFailures();
  equal([store.graphFailures(), changes], [{ failures: [], epoch: 1, working: 0 }, 2]);
  const [first, second] = [store.beginGraphWork(), store.beginGraphWork()];
  equal(store.graphFailures().working, 2);
  first();
  first();
  second();
  equal(store.graphFailures().working, 0);
  unsubscribe();
  equal(JSON.parse(store.failedStatusJson(JSON.stringify(fixture.waiting), fixture.message)), fixture.failed);
  for (const nothing of [JSON.stringify(fixture.settled), "", "not json", null]) equal(store.failedStatusJson(nothing, fixture.message), null);
  for (const rule of [...fixture.layout, ...fixture.consistency]) {
    const text = readFileSync(join(overlay, files.find((path) => path.endsWith(rule.file))!), "utf8");
    equal([text.includes(rule.present), rule.absent !== null && text.includes(rule.absent)], [true, false], rule.file);
  }
  const { graphKeyIntent } = await load("⌨️keymap/🟦️.ts");
  for (const { press, intent } of fixture.keys) equal(graphKeyIntent({ ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...press }), intent, JSON.stringify(press));
  const { renamableWidget } = await load("🏷️rename/🟦️.ts");
  for (const { id, expected } of fixture.rename.cases) equal(renamableWidget(JSON.stringify(fixture.rename.snapshot), id), expected, id);
  for (const nothing of ["", "not json", null]) equal(renamableWidget(nothing, "a"), null);
  const bundle = buildSync({ entryPoints: [patched("🔘️view-fit-control/🟦️.tsx")], bundle: true, write: false, format: "cjs", jsx: "automatic", external: ["react", "react/jsx-runtime"] }).outputFiles[0]!.text;
  const external = createRequire(join(live, "package.json"));
  const module = { exports: {} as Record<string, never> };
  new Function("require", "module", "exports", bundle)(external, module, module.exports);
  const { createElement } = external("react");
  const { renderToStaticMarkup } = external("react-dom/server");
  for (const { locale, hasSelection, group, buttons } of fixture.viewFit) {
    const markup: string = renderToStaticMarkup(createElement(module.exports.ViewFitControlV1, { locale, hasSelection, onFit: () => {} }));
    equal(markup.includes(`aria-label="${group}"`), true, markup);
    const found = [...markup.matchAll(/<button([^>]*)>([^<]*)<\/button>/gu)].map(([, attributes, label]) => ({ label, title: /title="([^"]*)"/u.exec(attributes!)![1], keys: /aria-keyshortcuts="([^"]*)"/u.exec(attributes!)![1], disabled: attributes!.includes(" disabled=") }));
    equal(found, buttons, locale);
  }
  const folders = { exports: {} as Record<string, (...args: unknown[]) => unknown> };
  new Function("require", "module", "exports", transformSync(readFileSync(patched("📎️local-folders/🟦️.tsx"), "utf8"), { loader: "tsx", format: "cjs", jsx: "automatic" }).code)(() => ({}), folders, folders.exports);
  for (const { pluginId, instanceId, loading, readable } of fixture.identityReadable) equal(folders.exports.localFolderIdentityReadableV1!(pluginId, instanceId, loading), readable, String(loading));
  const { navbarCollapseLevelV1 } = await load("🗜️collapse/🟦️.ts");
  for (const { widths, room, level } of fixture.collapse) {
    let applied = -1;
    equal([navbarCollapseLevelV1((step: number) => widths[(applied = step)]!, room), applied], [level, level], `room ${room}`);
  }
  const { world3dClearChrome } = await load("🪟️clear-chrome/🟦️.ts");
  const { PerspectiveCamera, Vector3 } = external("three");
  for (const { name, position, target, fov, width, height, inset, centreRow, distanceFactor } of fixture.clearChrome) {
    const pose = world3dClearChrome({ position, target }, [0, 0, 1], fov, height, inset);
    const camera = new PerspectiveCamera(fov, width / height, 0.01, 1000);
    camera.up.set(0, 0, 1);
    camera.position.set(...pose.position);
    camera.lookAt(...pose.target);
    camera.updateMatrixWorld();
    const row = ((1 - new Vector3(...target).project(camera).y) / 2) * height;
    const distance = (from: number[], to: number[]) => Math.hypot(...from.map((value, axis) => value - to[axis]!));
    equal([Math.round(row), Math.round((distance(pose.position, pose.target) / distance(position, target)) * 1000) / 1000], [centreRow, distanceFactor], name);
  }
  const { isUnmovedGraphCamera, openingGraphCamera } = await load("🚪️opening/🟦️.ts");
  for (const { stored, unmoved } of fixture.openingCamera.stored) equal(isUnmovedGraphCamera(stored), unmoved, JSON.stringify(stored));
  for (const { fitted, opened } of fixture.openingCamera.fitted) equal(openingGraphCamera(fitted), opened);
  const { onDemandNoticeDue } = await load("📢️notice/🟦️.ts");
  for (const { name, steps } of fixture.activationNotices) {
    const troubled = new Set<string>();
    for (const [pluginId, phase, due] of steps) equal(onDemandNoticeDue(troubled, { pluginId, phase }), due, `${name}: ${pluginId} ${phase}`);
  }
  console.log(`ok: ${files.length} patched files`);
} finally {
  rmSync(overlay, { recursive: true, force: true });
}
