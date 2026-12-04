import assert from "node:assert/strict";

const funnel = "/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts";
const reducer = "/🐚️Shell/♻️slice-reducers/🟦️.ts";
const binding = "__bimExampleSelectionProbe";
const sites = [
  ["const directOutcome = await dispatchDirectBrowserActorAction(", `if (verb === SET_ACTIVE_EXAMPLE_ACTION_ID) globalThis.${binding}({phase: "start", id: typeof action2.args?.exampleId === "string" ? action2.args.exampleId : null, seq: entry.provenance.inputSeq, offered: exampleOptionsRef.current.map(option => option.id)});\n    const directOutcome = await dispatchDirectBrowserActorAction(`],
  ['if (verb === SET_ACTIVE_EXAMPLE_ACTION_ID && outcome.kind === "applied") {', `if (verb === SET_ACTIVE_EXAMPLE_ACTION_ID) globalThis.${binding}({phase: "outcome", id: typeof action2.args?.exampleId === "string" ? action2.args.exampleId : null, seq: entry.provenance.inputSeq, outcome: outcome.kind, offered: exampleOptionsRef.current.map(option => option.id)});\n    if (verb === SET_ACTIVE_EXAMPLE_ACTION_ID && outcome.kind === "applied") {`],
  ["if (!active || core.loadedPluginsRef.current.find((entry2) => entry2.handle.pluginId === targetSession.pluginId)?.handle !== plugin) return outcome;", `globalThis.${binding}({phase: "owner", seq: entry.provenance.inputSeq, active: !!active, plugin: core.loadedPluginsRef.current.find(entry2 => entry2.handle.pluginId === targetSession.pluginId)?.handle === plugin});\n      if (!active || core.loadedPluginsRef.current.find((entry2) => entry2.handle.pluginId === targetSession.pluginId)?.handle !== plugin) return outcome;`],
  ["const memory = core.committedExamplesByProgramRef.current;", `globalThis.${binding}({phase: "focus", seq: entry.provenance.inputSeq, focused, offered: exampleOptionsRef.current.map(option => option.id)});\n      const memory = core.committedExamplesByProgramRef.current;`],
];
const reducerSite = 'return withField(state, "activeExampleId", resolveUpdatable(action.value, state.activeExampleId));';

function replaceOnce(body, [needle, replacement]) {
  assert.equal(body.split(needle).length, 2, `Selection probe site missing or ambiguous: ${needle}`);
  return body.replace(needle, replacement);
}

export function instrumentExampleSelection(body, kind) {
  if (kind === "funnel") return sites.reduce(replaceOnce, body);
  assert.equal(kind, "reducer");
  return replaceOnce(body, [reducerSite, `const exampleValue = resolveUpdatable(action.value, state.activeExampleId); globalThis.${binding}({phase: "selection", id: exampleValue, previous: state.activeExampleId}); return withField(state, "activeExampleId", exampleValue);`]);
}

export async function installExampleSelectionProbe(page) {
  const events = [];
  let overflow = false;
  await page.exposeBinding(binding, (_source, event) => {
    if (events.length < 128) events.push(event);
    else overflow = true;
  });
  for (const [suffix, kind] of [[funnel, "funnel"], [reducer, "reducer"]]) {
    await page.route(url => decodeURIComponent(url.pathname).endsWith(suffix), async route => {
      const response = await route.fetch();
      const body = instrumentExampleSelection(await response.text(), kind);
      await route.fulfill({ response, body });
    });
  }
  return { events, get overflow() { return overflow; } };
}
