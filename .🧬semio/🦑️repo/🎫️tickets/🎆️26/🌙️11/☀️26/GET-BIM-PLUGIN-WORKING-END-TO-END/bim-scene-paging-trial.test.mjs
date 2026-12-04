import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { helperTrialV1, transformTrialV1 } from "./bim-scene-paging-trial.mjs";

const root = "/@fs/Users/ueli/.l/3f08/s/bim-example/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const paths = {
  refresh: "/🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts",
  input: "/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts",
  command: "/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx",
};

test("transforms and parses only the three exact frozen Vite modules", async () => {
  const sources = {};
  for (const [name, path] of Object.entries(paths)) {
    const response = await fetch(`http://127.0.0.1:6307${root}${path}`);
    expect(response.status).toBe(200);
    sources[name] = await response.text();
    expect(transformTrialV1(name, sources[name])).toContain("/__bim-scene-paging-trial.js");
    expect(() => transformTrialV1(name, sources[name] + sources[name])).toThrow();
  }
  const helper = await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️scene-paging/🟦️.ts", "utf8");
  const transformed = helperTrialV1(helper, sources.refresh);
  expect(transformed).toContain("export function withMountedScenePagingV1");
  expect(transformed).not.toContain('"@semio-tech/');
  expect(() => helperTrialV1(helper, "")).toThrow();
});
