import { join } from "node:path";
import { readWasmProducersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/🟦️.ts";
import { resolveTypecheckPathsV1, runTypecheckV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🔣️.json" with { type: "json" };

const root = process.cwd();
const requested = process.argv.slice(2);
const touched = resolveTypecheckPathsV1(root, root, requested.length ? requested : ["✏️s/🔌️plugins/📐️cad", "✏️s/🧑‍💻dev/🎭️variants/📐️cad"]);
const result = await runTypecheckV1(root, touched, { allErrors: requested.length === 0, noImporters: false, declarations: false }, "en", {
  cacheDirectory: join(import.meta.dir, "🗑️generated", "typecheck-existing-cache"),
  producerIndex: { contracts: [], wasm: readWasmProducersV1(root, policy) },
  produceInputs: async targets => { throw Error(`The local fallback requires existing outputs from ${targets.join(", ")}`); },
  notice: console.error,
});
console.log(JSON.stringify(result, null, 2));
process.exitCode = result.status === "passed" ? 0 : 1;
