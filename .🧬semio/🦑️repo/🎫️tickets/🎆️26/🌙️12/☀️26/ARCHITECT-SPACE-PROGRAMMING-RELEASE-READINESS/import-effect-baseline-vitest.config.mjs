export default {
  plugins: [{ name: "isolate-previous-import-filter", enforce: "pre", transform(code, id) {
    if (!id.includes("document-load-effects/🟦️.ts")) return;
    const start = code.indexOf("    const fitting = opened.filter(");
    const end = code.indexOf("\n    for (const file of opened)", start);
    if (start < 0 || end < 0) throw new Error("Exact original-filter isolation boundary missing");
    return code.slice(0, start) + '    const fitting = opened.filter((file) => !exceedsCommandWireV1(baseSession.pluginId, file.contents, importAction));' + code.slice(end);
  } }],
  test: { include: ["🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts"], environment: "jsdom", maxWorkers: 1 },
};
