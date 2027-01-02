import { stat } from "node:fs/promises";
import { join } from "node:path";
import { checkoutSnapshotProtocolV1, visitCheckoutSnapshotRowLinesV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { CHANNEL_VERSION_PIN_PATH } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🔍️census/🟦️.ts";

const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const wireOwners = [
  "🧰️framework/🔨️modules/🧾️app-channel",
  `${os}/📡️spr/🧵️channel`,
  `${os}/🔌️plugin/🧬️guest-contract`,
];

type Cut = Readonly<{ sourceRoot: string; sourceDigest: string }>;

/** 🧬️ Checks the exact wire owners before joining separately frozen component and frontend sources. */
export async function assertFrozenBrowserWireV1(component: Cut, frontend: Cut, signal: AbortSignal): Promise<void> {
  const snapshotRows = checkoutSnapshotProtocolV1().rowsName;
  const observe = async ({ sourceRoot, sourceDigest }: Cut) => {
    const rows = new Map<string, string>();
    const length = (await stat(join(sourceRoot, snapshotRows))).size;
    const observed = await visitCheckoutSnapshotRowLinesV1(sourceRoot, length, signal, line => {
      const [, path] = line.split("\t", 2);
      if (path === undefined || path.split("/").some(segment => segment.startsWith("🧪"))) return;
      if (path === CHANNEL_VERSION_PIN_PATH || wireOwners.some(owner => path.startsWith(owner + "/"))) rows.set(path, line);
    });
    if (observed.digest !== sourceDigest || !rows.has(CHANNEL_VERSION_PIN_PATH)
      || wireOwners.some(owner => ![...rows.keys()].some(path => path.startsWith(owner + "/")))) {
      throw Error("Exact browser wire source observations required");
    }
    return rows;
  };
  const expected = await observe(component);
  const actual = await observe(frontend);
  for (const [path, row] of expected) if (actual.get(path) !== row) throw Error(`Browser wire contract differs between frozen cuts: ${path}`);
  for (const path of actual.keys()) if (!expected.has(path)) throw Error(`Unexpected browser wire input in frozen frontend: ${path}`);
}
