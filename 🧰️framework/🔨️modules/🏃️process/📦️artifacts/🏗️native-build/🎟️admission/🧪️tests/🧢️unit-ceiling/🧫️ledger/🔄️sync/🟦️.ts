import {mkdirSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {compactUnitHistoryV1,localUnitHistoryPathV1,readUnitHistoryV1,unitHistoryPathV1} from "../../../../🟦️.ts";

/** 📒️ The declared ledger input of the unit-ceiling laws: the measured unit history of a build host, kept as source so that every snapshot of the test carries it (the cache directory is never part of a snapshot). */
export const SHIPPED_UNIT_LEDGER_V1 = fileURLToPath(new URL("../📒️units.jsonl", import.meta.url));

/** 🔄️ Merges the live ledgers of a cache root (`.cache/b/r/m/components`) into the shipped ledger, newest observations per key kept (the policy window), rows ordered by time.
 * @see ../../🟦️.ts (`compactUnitHistoryV1`)
 * usage: bun 🔄️sync/🟦️.ts <cache root> */
export async function syncShippedUnitLedgerV1(cacheRoot: string, target = SHIPPED_UNIT_LEDGER_V1): Promise<number> {
  const histories = await Promise.all([target, unitHistoryPathV1(cacheRoot), localUnitHistoryPathV1(cacheRoot)].map(readUnitHistoryV1));
  const merged = compactUnitHistoryV1([...histories.flatMap((history) => [...history.values()].flat())]);
  const lines = [...merged.values()].flat().sort((left, right) => left.atMs - right.atMs || left.key.localeCompare(right.key)).map((row) => JSON.stringify(row));
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, lines.join("\n") + "\n");
  return lines.length;
}

if (import.meta.main) {
  const cacheRoot = process.argv[2];
  if (cacheRoot === undefined) throw Error("usage: bun 🔄️sync/🟦️.ts <cache root>");
  console.log(`${await syncShippedUnitLedgerV1(cacheRoot)} rows`);
}
