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

test("the command phase hands the plugin the resolved view context", () => {
  const command = read("../🔸️command/🟦️.tsx");
  expect(command.includes("injectActiveUtility(resolvedTargetViewState(session))")).toBe(true);
  expect(command.includes("injectActiveUtility(session.viewState)")).toBe(false);
});
