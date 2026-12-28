/** 🔌️ Every prop the command bar phases pick from the scope state is returned by that scope state. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const scope = read("../🔶️scope/🟦️.tsx");
const returned = new Set(scope.match(/\n {2}return \{([^\n]*)\};/)![1]!.split(",").map((name) => name.trim()));

test("the scope state returns resolveSyncTargetSession for the command phase", () => {
  expect(returned.has("resolveSyncTargetSession")).toBe(true);
});

test("the scope state returns every prop the command phase picks", () => {
  const picked = [...read("../🔸️command/🟦️.tsx").match(/Pick<ReturnType<typeof useScopeState>, ([^>]*)>/)![1]!.matchAll(/"([^"]+)"/g)].map((match) => match[1]!);
  expect(picked.filter((name) => !returned.has(name))).toEqual([]);
});

test("app commands carry the owner's address through the common view resolver", () => {
  const command = read("../🔸️command/🟦️.tsx");
  const funnel = read("../../🖱️shell-actions/🧭️input-funnel/🟦️.ts");
  expect(command).toContain("ownerPluginId !== target.pluginId");
  expect(command).toContain("controllerId: target.app.controllerId, action: commandId, commandAddress: address");
  expect(command).not.toContain("session.viewState");
  expect(funnel).toContain("buildDispatchViewState({");
  expect(funnel).toContain("hostArmedViewContext(baseDispatchViewState, toolCell.read().value, dispatchWindowId)");
  expect(funnel).toContain("const windowAction = !action.commandAddress && windowKind");
});
