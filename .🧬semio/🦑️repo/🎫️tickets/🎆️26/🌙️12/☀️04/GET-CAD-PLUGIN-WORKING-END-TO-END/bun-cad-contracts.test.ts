/** 🪪️ The exported CAD contract oracles, run without the package command that calls them. */
import { test } from "bun:test";
import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..", "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any");
const contracts = [
  ["🧬️schema/🧪️tests/🪪️document/🟦️.ts", "testCadDocumentContractOracle"],
  ["🧪️tests/🔭️view-commands/🟦️.ts", "testCadViewCommandFixtureAgainstThree"],
  ["✏️editor/🎭️modes/✏️edit/🪟️windows/🎚️config/🧬️schema/🧪️tests/🪪️document/🟦️.ts", "testCadWorldWindowConfigContract"],
  ["✏️editor/🎭️modes/✏️edit/🪟️windows/🫧️transient/🧬️schema/🧪️tests/🪪️document/🟦️.ts", "testCadWorldWindowTransientContract"],
] as const;

for (const [file, name] of contracts) test(name, async () => void (await import(resolve(root, file)))[name]());
