/** 🧩️ Exports that live importers need before their providers are published. Each is added to the served module only while
 * the live file does not export the name. */
const shell = "/🧱️elements/🏛️ShellHost";

export const missingExports = [
  {
    file: `${shell}/🧱️built-node-stores/🟦️.ts`,
    name: "windowUiBodiesV1",
    code: `
export function windowUiBodiesV1(current, heads) {
  const next = {};
  let changed = Object.keys(current).length !== heads.length;
  for (const [windowId, head] of heads) {
    const held = current[windowId];
    next[windowId] = held !== undefined && held.store === head.store && JSON.stringify(held.activity) === JSON.stringify(head.activity) ? held : head;
    if (next[windowId] !== held) changed = true;
  }
  return changed ? next : current;
}
`,
  },
  {
    file: `${shell}/🚧️agent-replacement-guard/🟦️.ts`,
    name: "agentDispatchAnswerV1",
    code: `
export function agentDispatchAnswerV1(run, outcome) {
  return Promise.resolve(outcome).then((settled) => (run.refused() ? "approval.required" : settled?.kind === "applied" ? null : "app.command.rejected"));
}
`,
  },
];

export function withMissingExports(id, source) {
  const file = id.split("?")[0];
  const added = missingExports.filter((entry) => file.endsWith(entry.file) && !new RegExp(`^export\\s[^\\n]*\\b${entry.name}\\b`, "m").test(source));
  return added.length === 0 ? null : { added: added.map((entry) => entry.name), code: source + added.map((entry) => entry.code).join("") };
}
