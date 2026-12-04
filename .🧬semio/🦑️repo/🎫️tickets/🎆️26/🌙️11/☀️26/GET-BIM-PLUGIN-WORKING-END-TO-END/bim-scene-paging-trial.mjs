import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const suffixes = {
  refresh: "/🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts",
  input: "/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts",
  command: "/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx",
};
const virtual = "/__bim-scene-paging-trial.js";
const inputOld = 'const dispatchViewState = action.callerViewState && retainedViewState ? ownedCallerViewContextV1(action.callerViewState, retainedViewState, targetSpawnedId, spawnedIdsRef.current) : retainedViewState;\n  if (!dispatchViewState) {\n    return refuse("view-state-unresolved", `window=${dispatchWindowId ?? ""}`);\n  }';
const inputNew = 'const resolvedDispatchViewState = action.callerViewState && retainedViewState ? ownedCallerViewContextV1(action.callerViewState, retainedViewState, targetSpawnedId, spawnedIdsRef.current) : retainedViewState;\n  if (!resolvedDispatchViewState) {\n    return refuse("view-state-unresolved", `window=${dispatchWindowId ?? ""}`);\n  }\n  let dispatchViewState;\n  try {\n    dispatchViewState = withMountedScenePagingV1(resolvedDispatchViewState, targetSession.app.windowKinds);\n  } catch (error) {\n    return refuse("dispatch-failed", String(error));\n  }';
const commandOld = "const dispatchViewState = injectActiveUtility(resolvedTargetViewState(target));";
const commandNew = 'let dispatchViewState;\n      try {\n        dispatchViewState = withMountedScenePagingV1(injectActiveUtility(resolvedTargetViewState(target)), target.app.windowKinds);\n      } catch {\n        showTransientNotice(shellLabel("ui.common.renderError"), "error");\n        return;\n      }';
const refreshOld = 'const windowRequests = [...viewState.treeWindows ?? []];\n    if (windowRequests.length === VIEW_CONTEXT_TREE_WINDOWS) {\n      const unrelated = windowRequests.findLastIndex((row) => row.bodyKey !== bodyKey);\n      const replace = unrelated >= 0 ? unrelated : windowRequests.findLastIndex((row) => !row.nodeKey.startsWith(WINDOW_RESOURCE.prefix));\n      windowRequests.splice(replace < 0 ? windowRequests.length - 1 : replace, 1);\n    }\n    windowRequests.push({ bodyKey, nodeKey: WINDOW_RESOURCE.sceneSupportKey, offset: 0, rows: 0 });\n    const packed = encodePackValue(viewContextWireValue({ ...viewState, treeWindows: windowRequests }));';
const refreshNew = "const packed = encodePackValue(viewContextWireValue(withScenePagingV1(viewState, [bodyKey], true)));";

function replaceOnce(source, old, next) {
  assert.equal(source.split(old).length, 2, `Missing or ambiguous trial anchor: ${old.slice(0, 80)}`);
  return source.replace(old, next);
}

export function transformTrialV1(kind, source) {
  const [old, next, name] = kind === "input" ? [inputOld, inputNew, "withMountedScenePagingV1"] : kind === "command" ? [commandOld, commandNew, "withMountedScenePagingV1"] : kind === "refresh" ? [refreshOld, refreshNew, "withScenePagingV1"] : [];
  assert.ok(old, `Unknown trial module ${kind}`);
  const transformed = `import { ${name} } from "${virtual}";\n` + replaceOnce(source, old, next);
  new Bun.Transpiler({ loader: "js" }).transformSync(transformed);
  return transformed;
}

export function helperTrialV1(source, refresh) {
  const route = name => {
    const matches = [...refresh.matchAll(new RegExp(`import \\{ ${name} \\} from "([^"]+)";`, "gu"))];
    assert.equal(matches.length, 1, `Missing unique served dependency for ${name}`);
    return matches[0][1];
  };
  let helper = replaceOnce(source, '"@semio-tech/framework-manifest/view-state-and-public-invocation"', JSON.stringify(route("VIEW_CONTEXT_TREE_WINDOWS")));
  helper = replaceOnce(helper, '"@semio-tech/ui-contract/window-resource"', JSON.stringify(route("WINDOW_RESOURCE")));
  return new Bun.Transpiler({ loader: "ts" }).transformSync(helper);
}

export async function installScenePagingTrialV1(page, home, sourceRoot) {
  const origin = new URL(home).origin;
  const root = `/@fs${resolve(sourceRoot)}/${elements}`;
  const urls = Object.fromEntries(Object.entries(suffixes).map(([name, suffix]) => [name, new URL(root + suffix, origin).href]));
  const sources = {};
  for (const [name, url] of Object.entries(urls)) {
    const response = await fetch(url, { signal: AbortSignal.timeout(10000) });
    assert.equal(response.status, 200, url);
    sources[name] = await response.text();
  }
  const helperSource = await readFile(resolve(process.cwd(), elements, "🔌️PluginRuntime/🚚️scene-paging/🟦️.ts"), "utf8");
  const helper = helperTrialV1(helperSource, sources.refresh);
  const transformed = Object.fromEntries(Object.entries(sources).map(([name, source]) => [name, transformTrialV1(name, source)]));
  const counts = { helper: 0, refresh: 0, input: 0, command: 0 };
  await page.route(url => url.origin === origin && url.pathname === virtual, route => { counts.helper++; return route.fulfill({ status: 200, contentType: "application/javascript", body: helper }); });
  for (const [name, url] of Object.entries(urls)) {
    const expected = new URL(url).pathname;
    await page.route(request => request.origin === origin && request.pathname === expected, async route => {
      const response = await route.fetch();
      assert.equal(response.status(), 200);
      assert.equal(await response.text(), sources[name], `Frozen ${name} source changed during trial`);
      counts[name]++;
      await route.fulfill({ response, body: transformed[name] });
    });
  }
  return () => { for (const [name, count] of Object.entries(counts)) assert.ok(count > 0, `Trial module was not loaded: ${name}`); console.log(`BIM scene paging trial applied: ${JSON.stringify(counts)}`); };
}
