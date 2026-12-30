/** 🔬️ Runs the generation2d assertion modules that declare no test runner and need no Rust build. */
const S = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const laws: readonly (readonly [string, string])[] = [
  [`${S}/🧵️preview-eval/🧪️tests/🔬️unit/🟦️.ts`, "testGeneration2dPreviewEvalRunContract"],
  [`${S}/✏️editor/🧪️tests/🪟️generation2d-window-camera-ownership/🟦️.ts`, "testGeneration2dWindowCameraOwnershipOracle"],
  [`${S}/🧬️schema/🧬️mutations/🧪️tests/🧪️gesture-leaves/🟦️.ts`, "generation2dGestureLeafTwinSelfTests"],
  [`${S}/✏️editor/🗣️terminology/🧪️tests/🔬️snapshot-fixture-asset/🟦️.ts`, "generation2dSnapshotFixtureAssetSelfTests"],
];
let failed = 0;
for (const [path, name] of laws) {
  try {
    const result = (await import(path))[name]();
    console.log(`pass ${name}${typeof result === "number" ? ` (${result})` : ""}`);
  } catch (error) {
    failed += 1;
    console.log(`FAIL ${name}: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
  }
}
process.exit(failed === 0 ? 0 : 1);
