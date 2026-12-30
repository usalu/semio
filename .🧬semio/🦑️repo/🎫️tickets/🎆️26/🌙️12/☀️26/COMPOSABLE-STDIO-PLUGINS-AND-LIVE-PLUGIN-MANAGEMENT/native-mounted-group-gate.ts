import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
import contract from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🧪️native-hub-group.json" with { type: "json" };

export function validate(evidence: any): void {
  assert(evidence.host && evidence.session && evidence.space && evidence.offer);
  assert(Array.isArray(evidence.groups));
  assert.deepEqual(evidence.groups.map((group: { tag: string }) => group.tag), contract.groups.map(group => group.tag));
  using db = new Database(":memory:");
  const project = db.query(`SELECT value ->> '$.action' AS action, value ->> '$.terminal' AS terminal,
    value ->> '$.generation' AS generation, value ->> '$.session' AS session,
    value ->> '$.host' AS host, value ->> '$.offer' AS offer,
    value -> '$.members' AS members, value -> '$.retained' AS retained
    FROM json_each(?1) ORDER BY CAST(key AS INTEGER)`);
  const witness = contract.groups.find(group => group.tag === contract.retain.tag)!.members;
  for (const [index, group] of contract.groups.entries()) {
    const rows = project.all(JSON.stringify(evidence.groups[index].steps)) as {
      action: string; terminal: string; generation: string | null; session: string;
      host: string; offer: string; members: string; retained: string;
    }[];
    assert.deepEqual(rows.map(row => [row.action, row.terminal]), [["load", "succeeded"], ["reload", "succeeded"], ["cancel", "cancelled"], ["unload", "succeeded"]]);
    assert(rows.every(row => row.host === evidence.host && row.session === evidence.session && row.offer === evidence.offer));
    assert(rows[0]!.generation && rows[1]!.generation && rows[0]!.generation !== rows[1]!.generation);
    assert.equal(rows[2]!.generation, rows[1]!.generation);
    assert.equal(rows[3]!.generation, null);
    assert.deepEqual(rows.map(row => JSON.parse(row.members)), contract.actions.map(action => action.mounted ? group.members : []));
    assert.deepEqual(rows.map(row => JSON.parse(row.retained)), contract.actions.map(() => group.tag === contract.retain.during ? witness : []));
  }
}

const capturePrefix = "native-hub-group-evidence ";

function capturedLines(stdout: string): string[] {
  return stdout.split(/\r?\n/u).filter(line => line.startsWith(capturePrefix));
}

export { readProtectedNativeMountedCapture } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🧊️native/🟦️.ts";

if (import.meta.main) {
  const input = process.argv[2];
  if (!input) throw new Error("usage: repo tools exec --light bun -- native-mounted-group-gate.ts <captured-evidence.json>");
  const text = await Bun.file(input).text();
  const captured = capturedLines(text);
  assert(captured.length <= 1, "Expected a single native mounted capture");
  validate(JSON.parse(captured.length ? captured[0]!.slice(capturePrefix.length) : text));
  console.log("Native mounted group evidence satisfies the retained-session contract");
}
