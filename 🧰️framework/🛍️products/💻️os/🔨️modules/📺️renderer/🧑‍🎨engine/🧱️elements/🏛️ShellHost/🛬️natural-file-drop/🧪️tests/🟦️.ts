import { posix } from "node:path";
import { liveChromeTargetV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { expect, it } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import folderScan from "../🧫️fixtures/folder-scan.json" with { type: "json" };
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { droppedWindowV1, FILE_DROP_TARGET_ATTRIBUTE, installNaturalFileDropV1, readDroppedTreeV1 } from "../🟦️.ts";
import { FILE_DROP_BYTES_ARG, FILE_DROP_TYPES_ARG, importDroppedFilesV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";

it.each(fixture.windows)("$name", ({ target, active, window, under }) => {
  document.body.innerHTML = fixture.page;
  const found = droppedWindowV1(document, document.getElementById(target), active);
  expect([found?.element.id, found?.under]).toEqual([window, under]);
});

it("has no window to offer a page without one", () => {
  document.body.innerHTML = "<header></header>";
  expect(droppedWindowV1(document, document.body, "active")).toBeNull();
});

it("marks the window or standalone canvas under an OS file drag", () => {
  document.body.innerHTML = fixture.page;
  const uninstall = installNaturalFileDropV1(document, async () => {});
  const Event = document.defaultView!.Event;
  try {
    for (const { type, target, types, marked } of fixture.highlights) {
      const event = new Event(type, { bubbles: true, cancelable: true });
      Object.defineProperty(event, "dataTransfer", { value: { types, files: [] } });
      document.getElementById(target)!.dispatchEvent(event);
      const highlighted = document.querySelectorAll(`[${FILE_DROP_TARGET_ATTRIBUTE}]`);
      expect(Array.from(highlighted, (element) => element.id)).toEqual(marked === null ? [] : [marked]);
    }
  } finally {
    uninstall();
  }
});

it.each(fixture.files)("hands $name to the window's app only when it takes the format", async ({ name, imported }) => {
  const app = { controllerId: "controller", commands: [{ id: "import", args: [{ id: FILE_DROP_TYPES_ARG, schema: { options: fixture.takes.map((value) => ({ value })) } }, { id: FILE_DROP_BYTES_ARG, schema: { max: 1024 } }] }], modes: [] } as unknown as AppDefinition;
  const opened: string[] = [];
  const dispatched: string[] = [];
  const taken = importDroppedFilesV1(app, "active", [new File([""], name)], { open: async (file) => void opened.push(file.name), dispatch: async (action) => void dispatched.push(action.action), refuse: () => {}, report: () => {} });
  await taken;
  expect([taken !== undefined, dispatched]).toEqual([imported, imported ? ["import"] : []]);
  expect(opened).toEqual([]);
});

it.each(fixture.styles)("shares and removes the fallback highlight with $name", ({ adopted, replacement }) => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  const page = frame.contentDocument!;
  Object.defineProperty(page.defaultView!, "CSSStyleSheet", { value: replacement ? class { replaceSync() {} } : class {}, configurable: true });
  Object.defineProperty(page, "adoptedStyleSheets", { value: adopted ? [] : undefined, writable: true, configurable: true });
  let first: (() => void) | undefined, second: (() => void) | undefined;
  try {
    first = installNaturalFileDropV1(page.defaultView!, async () => {});
    second = installNaturalFileDropV1(page.defaultView!, async () => {});
    const styles = page.head.querySelectorAll("style");
    expect(styles).toHaveLength(1);
    expect(Array.from(styles[0]!.sheet!.cssRules, rule => rule.cssText).join(" ")).toContain("data-file-drop-target");
    first();
    first();
    expect(page.head.querySelectorAll("style")).toHaveLength(1);
    second();
    expect(page.head.querySelectorAll("style")).toHaveLength(0);
  } finally { first?.(); second?.(); frame.remove(); }
});

it("resolves repeated window IDs and delivers files only inside the receiving shell", () => {
  const { shells, target, active, name, opened } = fixture.receivers;
  document.body.innerHTML = shells.map(id => `<section id="${id}">${fixture.page}</section>`).join("");
  const received: string[] = [];
  const roots = shells.map(id => document.getElementById(id)!);
  const releases = roots.map(root => installNaturalFileDropV1(document, async () => { received.push(root.id); }, undefined, undefined, undefined, at => root.contains(at as Node)));
  try {
    const receiver = document.getElementById(target)!;
    const bar = receiver.querySelector("header")!;
    const event = new Event("drop", { bubbles: true, cancelable: true });
    Object.defineProperty(event, "dataTransfer", { value: { types: ["Files"], files: [new File([""], name)] } });
    bar.dispatchEvent(event);
    expect(received).toEqual(opened);
    expect(droppedWindowV1(receiver, bar, active)?.element).toBe(receiver.querySelector("#active"));
    expect(droppedWindowV1(receiver, roots[0]!.querySelector("canvas"), active)).toBeNull();
  } finally {
    releases.forEach(release => release());
  }
});

it("retires a queued file drop when the shell unmounts", () => {
  const received: string[] = [];
  let deliver: (() => void) | undefined;
  const uninstall = installNaturalFileDropV1(document, async file => { received.push(file.name); }, undefined, undefined, take => { deliver = take; return true; });
  const event = new Event("drop", { cancelable: true });
  Object.defineProperty(event, "dataTransfer", { value: { types: ["Files"], files: [new File([""], fixture.receivers.name)] } });
  document.dispatchEvent(event);
  uninstall();
  expect(deliver).toBeDefined();
  deliver!();
  expect(received).toEqual([]);
});

it.each(fixture.programs)("routes $window with focus on $focus and guest loaded $loaded", ({ window, focus, loaded, owner }) => {
  const app = (id: string) => ({ id, controllerId: "editor" });
  const plugin = (id: string) => ({ handle: { pluginId: id }, manifest: { apps: [app(id)] } });
  const target = liveChromeTargetV1({
    session: { pluginId: "host", instanceId: 1, app: app("host"), viewState: {} },
    hostMode: true, activeWindowIdRef: { current: focus }, spawnedIdsRef: { current: ["guest"] },
    panel: { spawnedApps: [{ id: "guest", appId: "guest", pluginId: "guest", instanceId: 2 }] },
    contributorInstancesRef: { current: new Map() }, loadedPlugins: loaded ? [plugin("host"), plugin("guest")] : [plugin("host")],
    sealed: { sealed: () => false }, action: { controllerId: "editor", action: "paste", args: { windowId: window } },
  } as unknown as Parameters<typeof liveChromeTargetV1>[0]);
  expect(target?.app.id ?? null).toBe(owner);
});

const droppedFile = (name: string, open?: (done: (file: File) => void) => void) => ({
  name,
  isFile: true,
  isDirectory: false,
  file: open ?? ((done: (file: File) => void) => done(new File([name], name))),
});
type DropEntry = Parameters<typeof readDroppedTreeV1>[0][number];
const droppedFolder = (name: string, entries: readonly DropEntry[]): DropEntry => ({
  name, isFile: false, isDirectory: true,
  createReader: () => {
    let read = false;
    return { readEntries: (done) => { done(read ? [] : entries); read = true; } };
  },
});

it("reports dropped folder discovery in order and preserves nested sidecar paths", async () => {
  const [model, mesh, image] = folderScan.files;
  const entries = [
    droppedFile(model!),
    droppedFolder("models", [droppedFile(folderScan.hidden), droppedFile(posix.basename(mesh!)), droppedFile(posix.basename(image!))]),
  ];
  const progress: number[] = [];
  const files = await readDroppedTreeV1([droppedFolder(folderScan.folder, entries)], { progress: count => progress.push(count) });
  expect(files.map(file => file.name)).toEqual([...folderScan.files].sort().map(file => posix.join(folderScan.folder, file)));
  expect(progress).toEqual(folderScan.progress);
});

it("cancels a pending directory page before it can visit the remaining entries", async () => {
  let arrive: ((entries: readonly DropEntry[]) => void) | undefined;
  let visited = 0;
  const entry: DropEntry = {
    name: folderScan.folder, isFile: false, isDirectory: true,
    createReader: () => ({ readEntries: done => { arrive = done; } }),
  };
  const controller = new AbortController();
  const reading = readDroppedTreeV1([entry], { signal: controller.signal });
  const result = reading.catch(error => error);
  const reason = new Error(folderScan.label);
  controller.abort(reason);
  const settled = await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("pending"), 30))]);
  arrive?.([droppedFile(folderScan.later, done => { visited++; done(new File([], folderScan.later)); })]);
  expect(settled).toBe(reason);
  expect(visited).toBe(0);
});

it("retires an active folder scan when the shell unmounts", async () => {
  let arrive: ((file: File) => void) | undefined;
  const entry = droppedFolder(folderScan.folder, [droppedFile(folderScan.later, done => { arrive = done; })]);
  let result: Promise<unknown> | undefined;
  const uninstall = installNaturalFileDropV1(document, async () => {}, (_files, _target, _point, tree) => {
    result = tree!().catch(error => error);
    return result.then(() => {});
  });
  const event = new Event("drop", { cancelable: true });
  Object.defineProperty(event, "dataTransfer", { value: { types: ["Files"], items: [{ webkitGetAsEntry: () => entry }] } });
  document.dispatchEvent(event);
  await Promise.resolve();
  await Promise.resolve();
  uninstall();
  expect(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("pending"), 30))])).toMatchObject({ name: "AbortError" });
  arrive?.(new File([], folderScan.later));
});
