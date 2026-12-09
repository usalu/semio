/** 📏️ Subject adapter of the file-budget case: the file budget of the owned component model request and the roster its policies name.
 *
 * @see ./🥒️.feature
 * @see ../../🟦️.ts
 * @see ../../../🟦️.ts
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { strict as assert } from "node:assert";
import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { descriptorEmitterBindingPolicyV1 } from "../../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { HOST_GUEST_CONTRACT_RECORD_FILE } from "../../../../🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { actorPreparationPolicyV1 } from "../../../🌱️actor-preparation/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with { type: "json" };
import { componentModelRequestV1 } from "../../🟦️.ts";

const VECTORS = "shared://📏️file-budget/🔣️.json";
const MODES = ["prototype", "release"] as const;

type Vectors = { readonly intent: object; readonly generation: string; readonly roster: Readonly<Record<(typeof MODES)[number], readonly string[]>> };

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 📏️ The budget the owned request grants and the roster the owned policies name, per mode. */
function budgets(ctx: AdapterContext) {
  const fixture = vectors(ctx), products = realpathSync(mkdtempSync(join(tmpdir(), "cm-")));
  try {
    return { projection: Object.fromEntries(MODES.map((mode) => {
      const request = componentModelRequestV1(products, { ...fixture.intent, mode }, fixture.generation);
      const roster = [...new Set([...Object.values(schema.definitions.Protocol.const), HOST_GUEST_CONTRACT_RECORD_FILE, actorPreparationPolicyV1.image, actorPreparationPolicyV1.receipt, ...(mode === "prototype" ? [descriptorEmitterBindingPolicyV1.name] : [])])].sort();
      assert.deepEqual(roster, [...fixture.roster[mode]].sort(), `the policies of the ${mode} mode name another roster than the committed one`);
      assert.equal(request.maximumFiles, roster.length, `the ${mode} budget is not the size of its roster`);
      return [mode, { maximumFiles: request.maximumFiles, roster }];
    })) };
  } finally {
    rmSync(products, { recursive: true, force: true });
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: { "budget-covers-complete-roster": { subject: budgets } },
});
