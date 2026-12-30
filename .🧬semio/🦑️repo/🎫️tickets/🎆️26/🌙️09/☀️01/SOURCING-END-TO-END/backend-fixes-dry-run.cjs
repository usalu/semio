/** Guarded preparation; default checks applicability without writing. Use --apply only after source cut is confirmed. */
const fs = require("node:fs");
const path = require("node:path");
const root = process.cwd();
const edits = [
  { file: "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts", replacements: [
    ["  const run = async (control: ResourceLeaseControl, captured?: ViteCapturedInputsV1) => {", "  const run = async (control: ResourceLeaseControl, captured?: ViteCapturedInputsV1, recheck?: () => Promise<void>) => {"],
    ["      if (captured) await captured.recheck();\n      if (!captured && !failures.length", "      if (captured) await captured.recheck();\n      if (recheck) await recheck();\n      if (!captured && !failures.length"],
    ["  if (!options.projectArtifactConfig) return withViteArtifactInputsV1(inputs, run);", "  if (!options.projectArtifactConfig) return withViteArtifactInputsV1(inputs, (control, recheck) => run(control, undefined, recheck));"]
  ] },
  { file: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts", replacements: [
    ["(work.environment.SEMIO_WASM_OPT ?? process.env.SEMIO_WASM_OPT)", "(work.environment?.SEMIO_WASM_OPT ?? process.env.SEMIO_WASM_OPT)"]
  ] }
];
const outputs = edits.map(({file,replacements}) => {
  const absolute = path.join(root,file); let text = fs.readFileSync(absolute,"utf8");
  for (const [before,after] of replacements) {
    if (text.split(before).length !== 2) throw Error(`Expected exactly one current match in ${file}: ${before}`);
    text = text.replace(before,after);
  }
  return {absolute,file,text};
});
if (process.argv.slice(2).includes("--apply")) for (const row of outputs) fs.writeFileSync(row.absolute,row.text);
console.log((process.argv.slice(2).includes("--apply") ? "APPLIED" : "DRY RUN") + ": " + outputs.map(row => row.file).join("\n"));
