import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { isAbsolute, relative } from "node:path";
import { fileURLToPath } from "node:url";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const launcher = relative(workspace, fileURLToPath(new URL("browser-descriptor-producer.ts", import.meta.url))).replaceAll("\\", "/");
export const browserProducerReceiptCommandV1 = "repo tools exec --light bun -- ./" + launcher;

/** 🧭️ Returns the fixed, authored browser descriptor producer arguments. */
export function browserProducerArgumentsV1(registered = false, snapshotRoot?: string): string[] {
  assert(!snapshotRoot || registered && isAbsolute(snapshotRoot) && !/[\r\n\0]/u.test(snapshotRoot), "A retained snapshot needs an absolute root and registered placement");
  return ["repo", "dev", "browser-describe", ...roster.owners.map(owner => owner.id), ...(registered ? [] : ["--compiler-placement=repository"]), ...(snapshotRoot ? ["--snapshot-root", snapshotRoot] : [])];
}

function producerCommandV1(command: string): { registered: boolean; snapshotRoot?: string } | undefined {
  if (command === browserProducerReceiptCommandV1) return { registered: false };
  const registered = browserProducerReceiptCommandV1 + " --registered";
  if (command === registered) return { registered: true };
  const prefix = registered + " --snapshot-root=";
  if (!command.startsWith(prefix)) return;
  const snapshotRoot = command.slice(prefix.length);
  if (!isAbsolute(snapshotRoot) || /[\r\n\0]/u.test(snapshotRoot)) return;
  return { registered: true, snapshotRoot };
}

/** 🧭️ Reads placement from the same strictly admitted launcher command. */
export function browserProducerRegisteredV1(command: string): boolean {
  const mode = producerCommandV1(command);
  assert(mode, "Unexpected browser launcher command");
  return mode.registered;
}

type Receipt = { id: string; pid?: number; command: string; state: string; exitCode?: number | null };
type Report = { id: string; parentPid: number; argv: string[]; exitCode: number };

/** 🪪️ Binds the exact managed launcher and its successful child to the same run. */
export function browserProducerProofV1(id: string, receipt: Receipt, report: Report): boolean {
  const mode = producerCommandV1(receipt.command);
  return !!mode && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id) && receipt.id === id && report.id === id
    && Number.isSafeInteger(receipt.pid) && receipt.pid === Number(id.split("-")[1]) && receipt.pid === report.parentPid
    && receipt.state === "finished" && receipt.exitCode === 0 && report.exitCode === 0
    && Array.isArray(report.argv) && JSON.stringify(report.argv) === JSON.stringify(browserProducerArgumentsV1(mode.registered, mode.snapshotRoot));
}

/** 📋️ Reads the managed browser launcher and requires its bound report after settlement. */
export async function readBrowserProducerV1(id: string, expectedSnapshotRoot?: string): Promise<Receipt> {
  assert.match(id, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  const receipt = JSON.parse(await readFile(new URL("../../../../../../../.cache/f/runs/" + id + "/run.json", import.meta.url), "utf8")) as Receipt;
  assert.equal(receipt.id, id);
  const mode = producerCommandV1(receipt.command);
  assert(mode, "Unexpected browser launcher command");
  if (expectedSnapshotRoot !== undefined) assert.equal(mode.snapshotRoot, expectedSnapshotRoot, "Snapshot root differs from ordered request");
  assert.equal(receipt.pid, Number(id.split("-")[1]));
  if (receipt.state !== "running") {
    const report = JSON.parse(await readFile(new URL("🗑️generated/browser-descriptor-" + id + ".json", import.meta.url), "utf8")) as Report;
    assert(browserProducerProofV1(id, receipt, report), "Browser descriptor launcher did not succeed with the exact command");
  }
  return receipt;
}
