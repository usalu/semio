import assert from "node:assert/strict";
import { parseNativeBrowserArgsV1 } from "./poc-native-browser.mjs";

export function parseSmokeArgs(args) {
  const [directory, ...rest] = args;
  const { engine, flags } = parseNativeBrowserArgsV1(rest);
  assert(directory && !directory.startsWith("--"), "Pass the assembled Procedural trial directory before optional flags.");
  const selected = new Set(flags);
  assert.equal(selected.size, flags.length, "Do not repeat flags.");
  for (const flag of selected) assert(["--initial-example", "--svg", "--drag", "--retention", "--baseline-svg", "--baseline-svg-menu", "--editor-focus", "--retention-diagnostics", "--direct-cold"].includes(flag), `Unknown argument: ${flag}`);
  assert(!["--baseline-svg", "--baseline-svg-menu"].every(flag => selected.has(flag)), "Choose one baseline SVG entry.");
  assert(!["--baseline-svg", "--baseline-svg-menu"].some(flag => selected.has(flag)) || !["--svg", "--drag", "--retention"].some(flag => selected.has(flag)), "Baseline SVG excludes edit, drag and retention options.");
  assert(!selected.has("--retention-diagnostics") || selected.has("--retention"), "Retention diagnostics require --retention.");
  return { directory, browser: engine, directCold: selected.has("--direct-cold"), retentionDiagnostics: selected.has("--retention-diagnostics"), editorFocus: selected.has("--editor-focus"), initialExample: selected.has("--initial-example"), svg: selected.has("--svg"), drag: selected.has("--drag"), retention: selected.has("--retention"), baselineSvg: selected.has("--baseline-svg"), baselineSvgMenu: selected.has("--baseline-svg-menu") };
}
