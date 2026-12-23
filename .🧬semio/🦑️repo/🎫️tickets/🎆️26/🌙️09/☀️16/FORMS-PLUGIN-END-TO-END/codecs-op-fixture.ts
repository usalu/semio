/** Fills the bytes of the shared Forms operation fixture from the TypeScript encoder; the Rust test proves them independently. */
import { encodeFormsOp } from "../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🟦️.ts";
import { portableValue } from "../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🧱️neutral/🟦️.ts";
const path = process.argv[2]!, fixture = await Bun.file(path).json();
for (const row of fixture.cases) row.hex = Buffer.from(encodeFormsOp({ mutation: row.mutation, payload: portableValue(row.payload) as never })).toString("hex");
await Bun.write(path, JSON.stringify(fixture, null, 1) + "\n");
