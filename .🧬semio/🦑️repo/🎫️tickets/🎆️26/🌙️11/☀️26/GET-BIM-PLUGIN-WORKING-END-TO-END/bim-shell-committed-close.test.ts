import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

type Decision = { onCommitted(receipt: Readonly<{ layout: string[] }>): void; onAbandoned(): void };
const stage = new URL("./🗑️generated/bim-shell-ordered-retirement-stage/", import.meta.url);
const review = JSON.parse(readFileSync(new URL("review.json", stage), "utf8"));
const row = review.changes.find(({path}: {path:string}) => path.includes("🏛️ShellHost/"));
const source = readFileSync(new URL(row.after, stage), "utf8");
const anchor = /onWindowClose=\{(async \(windowId, isCurrent\) => \{[\s\S]+?)\}\s*onWindowOpenInNewWindow=/u;
const body = source.match(anchor)![1]!;

/** 🧰️ Invokes the exact staged Shell close callback with a controlled owner and layout. */
async function setup(lastSpawned = false) {
  const events: unknown[] = [];
  const closeOrderRef = { current: Promise.resolve() };
  const spawned = { id:"bim", pluginId:"bim", appId:"bim", instanceId:7, label:"BIM" };
  const app = { id:"bim" };
  const panel = { spawnedApps:[spawned], activePanelTab:"work", activeSpawnedId:"bim" };
  const scope = {
    hostMode: lastSpawned,
    panel: lastSpawned ? panel : null,
    effectiveModeLayoutRef: { current: lastSpawned ? ["bim:plan"] : ["plan","sheet"] },
    extraWindowInstancesRef: { current: [{ id: "plan" }, { id: "sheet" }] },
    closeOrderRef,
    modeLayoutStacksV1: (ids: string[]) => [{ windowIds: ids }],
    handleModeLayoutChange: (layout: string[]) => events.push(["layout",layout]),
    world3dWindowViewRegistry: {
      retireWindow: (id: string) => events.push(["projection-retired",id]),
      retireOwner: (id: string) => events.push(["projection-owner-retired",id]),
    },
    clearPendingWorldProjection: (id: string) => events.push(["projection-cleared",id]),
    shellLabelTextV1: (id: string) => id,
    noteShellCommand: async (_id: string, _label: string, detail: object) => { events.push(["journal",detail]); },
    spawnedIdOfWindowInstanceV1: () => spawned.id,
    spawnedWindowInstanceIdV1: (program: string, window: string) => program + ":" + window,
    loadedPlugins: [{ handle: { pluginId: "bim" }, manifest: { apps: [app] } }],
    spawnedWorkspacesRef: { current: {
      read: () => ({ windows: [{ id: "plan" }] }),
      retire: () => events.push(["workspace-retired"]),
    } },
    sessionRef: { current: { viewState: panel } },
    session: { viewState: panel },
    parsePanelState: (value: unknown) => value,
    admitProgramRetirementRef: { current: async () => ({
      current: () => true,
      retire: async () => { events.push(["program-retired"]); return true; },
      release: () => events.push(["retirement-released"]),
    }) },
    updateSpacePanelFrom: (update: (value: typeof panel) => { spawnedApps: unknown[] }) =>
      events.push(["panel", update(panel).spawnedApps]),
    buildSpacePanelState: (spawnedApps: unknown[]) => ({ spawnedApps }),
    writeUtilityRegister: (id: string) => events.push(["register-cleared",id]),
    dispatch: ({type,value,windowIds}: {type:string;value?:(current: {id:string}[]) => void;windowIds?:string[]}) => {
      events.push([type,windowIds ?? []]);
      value?.(scope.extraWindowInstancesRef.current);
    },
  };
  const transpiler = new Bun.Transpiler({ loader: "ts" });
  const expression = transpiler.transformSync("export default ({" + Object.keys(scope).join(",") + "}) => " + body + ";");
  const module = await import("data:text/javascript;base64," + Buffer.from(expression).toString("base64"));
  const close: (window: string, isCurrent: () => boolean) => Promise<Decision | false> = module.default(scope);
  return { close, events, scope };
}

test("the staged Shell applies layout and instance retirement only on Canvas commit", async () => {
  expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
  const { close, events, scope } = await setup();
  const plan = await close("plan", () => true);
  if (!plan) throw Error("Close unexpectedly refused");
  expect(events).toEqual([["journal",{windowId:"plan"}]]);
  expect(scope.extraWindowInstancesRef.current).toHaveLength(2);
  plan.onCommitted({ layout: ["sheet"] });
  expect(events).toEqual([
    ["journal",{windowId:"plan"}],["layout",["sheet"]],["projection-cleared","plan"],["projection-retired","plan"],
    ["WINDOWS_RETIRED",["plan"]],["SET_EXTRA_WINDOW_INSTANCES",[]],
  ]);
  expect(scope.extraWindowInstancesRef.current).toEqual([{id:"sheet"}]);
});

test("abandoning the original close releases the queue and skips all layout cleanup", async () => {
  const { close, events, scope } = await setup();
  const plan = await close("plan", () => true);
  if (!plan) throw Error("Close unexpectedly refused");
  let allowed = true;
  const pending = close("sheet", () => allowed);
  await Promise.resolve();
  expect(events).toEqual([["journal",{windowId:"plan"}]]);
  allowed = false;
  plan.onAbandoned();
  expect(await pending).toBe(false);
  expect(scope.extraWindowInstancesRef.current).toHaveLength(2);
  expect(events).toEqual([["journal",{windowId:"plan"}]]);
});

test("the last spawned pane reconciles the committed layout before removing its retired workspace", async () => {
  const { close, events } = await setup(true);
  const plan = await close("bim:plan", () => true);
  if (!plan) throw Error("Close unexpectedly refused");
  expect(events).toEqual([["journal",{windowId:"bim:plan"}],["program-retired"]]);
  plan.onCommitted({layout:[]});
  expect(events).toEqual([
    ["journal",{windowId:"bim:plan"}],["program-retired"],["layout",[]],["panel",[]],["workspace-retired"],
    ["projection-owner-retired","bim:bim:7"],["register-cleared","bim:plan"],["projection-cleared","bim:plan"],
    ["projection-retired","bim:plan"],["WINDOWS_RETIRED",["bim:plan"]],["SET_EXTRA_WINDOW_INSTANCES",[]],["retirement-released"],
  ]);
});

test("an abandoned close finalizes only a spawned program already retired by its lease", async () => {
  const { close, events } = await setup(true);
  const plan = await close("bim:plan", () => true);
  if (!plan) throw Error("Close unexpectedly refused");
  plan.onAbandoned();
  expect(events).toEqual([
    ["journal",{windowId:"bim:plan"}],["program-retired"],["panel",[]],["workspace-retired"],
    ["projection-owner-retired","bim:bim:7"],["register-cleared","bim:plan"],["retirement-released"],
  ]);
});
