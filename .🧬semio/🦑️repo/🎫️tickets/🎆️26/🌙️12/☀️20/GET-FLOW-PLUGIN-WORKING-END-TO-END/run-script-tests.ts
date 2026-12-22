/** 🧪️ Runs every Flow script-owned source test in one process under in-process script invocations and reports each result. */
import { resolve } from "node:path";

const repoRoot = process.cwd();
const routing = await import(resolve(repoRoot, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const flow = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow", plugin = "✏️s/🔌️plugins/🌊️flow";
const family = `${flow}/🧪️tests/🔬️rust-package-commands/🟦️.ts`, browser = `${flow}/🎁️browser-package/📦️packages/🦀️rust`;
const artifact = `${flow}/🗿️artifacts/🌊️flow`, brep = `${plugin}/🧩️extensions/📐️brep`, editor = `${plugin}/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`;
type Row = readonly [label: string, module: string, name: string | null, root: string | null, args?: readonly string[]];
const owned = (name: string): Row => [name, `${flow}/🎁️browser-package/🧪️tests/🔬️rust-package-commands/🟦️.ts`, name, browser];
const rows: Row[] = [
  ...["runSourceTestScript", "runGeometryOwnershipTestScript", "runRetainedReceiptSourceScript", "runRetainedGrantSourceScript", "runDagSourceCustodyScript", "runHostSourceCustodyScript", "runOriginalVcsClosureScript"].map(owned),
  ["form-source", family, "runFormSourceScript", `${flow}/📦️packages/🦀️rust`, []],
  ["brep canonical-architecture --oracle-only", `${brep}/🧪️tests/🔬️rust-package-commands/🟦️.ts`, "runCanonicalArchitectureScript", `${brep}/📦️packages/🦀️rust`, ["--oracle-only"]],
  ...["brepExtensionRetirementOracle", "geometryInferenceOracle", "channelIdentityOracle"].map((name): Row => [name, `${brep}/🧪️tests/🔬️extension-guest-standalone/🟦️.ts`, name, `${brep}/📦️packages/🦀️rust`]),
  ...["selected-copy-source", "slider-labels-fixture", "framework-flow-physical-retirement"].map((verb): Row => [`verify ${verb}`, `${artifact}/🧪️tests/🔬️rust-package-commands/🟦️.ts`, "runOwnedVerifyScript", `${artifact}/📦️packages/🦀️rust`, [verb]]),
  ["contributions-receiver", `${editor}/🧪️tests/🎟️contributions/🟦️.ts`, "testFlowContributionsReceiver", null],
  ["flow-window-ownership oracle", `${editor}/🎭️modes/✏️edit/🪟️windows/🌊️main/🎚️config/🧪️tests/🔬️window/🟦️.ts`, "testFlowWindowOwnershipOracle", null],
  ["editor source-contract", `${editor}/🧪️tests/🔬️source-contract/🟦️.ts`, null, null],
];
for (const [label, module, name, root, args] of rows) {
  try {
    await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({ version: 1, owner: "test:flow-source", maximumElapsedMilliseconds: 600000 }, {}, Date.now()), async (invocation: unknown) => {
      const owner = await import(resolve(repoRoot, module));
      if (name === null) return;
      if (root === null) return owner[name]();
      const packageRoot = resolve(repoRoot, root);
      return name.startsWith("run") ? owner[name]({ root: packageRoot, repoRoot, invocation }, ...(args ? [[...args]] : [])) : owner[name](packageRoot);
    });
    console.log(`RESULT passed ${label}`);
  } catch (error) {
    console.log(`RESULT failed ${label}: ${String((error as Error)?.message ?? error).slice(0, 600).replaceAll("\n", " | ")} @ ${String((error as Error)?.stack).split("\n").filter((line) => line.includes("🌊️flow") && line.trim().startsWith("at ")).slice(0, 2).join(" ").replaceAll(repoRoot, "")}`);
  }
}
