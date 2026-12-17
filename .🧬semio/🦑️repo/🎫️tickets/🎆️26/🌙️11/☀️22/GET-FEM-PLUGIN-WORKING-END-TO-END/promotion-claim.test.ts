import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { claimBackgroundPromotionV1, nameBackgroundPromotionV1, releaseBackgroundPromotionV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import { sealedEntryOfV1, sealedPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

test("claim generation prevents an expired claimant from naming or deleting its successor", () => {
  const entry = sealedEntryOfV1(join(import.meta.dir, "🗑️generated", crypto.randomUUID()), "tool.ts");
  const first = claimBackgroundPromotionV1(entry, 1);
  expect(first.status).toBe("claimed");
  if (first.status !== "claimed") throw Error("claim absent");
  expect(claimBackgroundPromotionV1(entry, 2)).toEqual({ status: "joined", pid: process.pid });
  const second = claimBackgroundPromotionV1(entry, sealedPolicyV1.lock.leaderMaximumMilliseconds + 2);
  expect(second.status).toBe("claimed");
  if (second.status !== "claimed") throw Error("successor absent");
  expect(nameBackgroundPromotionV1(entry, first.token, process.pid, 3)).toBe(false);
  releaseBackgroundPromotionV1(entry, first.token);
  expect(claimBackgroundPromotionV1(entry, sealedPolicyV1.lock.leaderMaximumMilliseconds + 3)).toEqual({ status: "joined", pid: process.pid });
  expect(nameBackgroundPromotionV1(entry, second.token, process.pid, 4)).toBe(true);
  releaseBackgroundPromotionV1(entry, second.token);
  expect(claimBackgroundPromotionV1(entry, 5).status).toBe("claimed");
});

test("an exclusive promotion blocks a second background launch", () => {
  const entry = sealedEntryOfV1(join(import.meta.dir, "🗑️generated", crypto.randomUUID()), "tool.ts");
  mkdirSync(entry.directory, { recursive: true });
  const holder = new Database(entry.lock);
  holder.exec("BEGIN EXCLUSIVE");
  try { expect(claimBackgroundPromotionV1(entry, 1)).toEqual({ status: "busy" }); } finally { holder.close(); }
});

test("a handoff blocked by the promoted process expires even when its launcher remains alive", () => {
  const entry = sealedEntryOfV1(join(import.meta.dir, "🗑️generated", crypto.randomUUID()), "tool.ts");
  const claim = claimBackgroundPromotionV1(entry, 1);
  if (claim.status !== "claimed") throw Error("claim absent");
  const holder = new Database(entry.lock);
  holder.exec("BEGIN EXCLUSIVE");
  try { expect(nameBackgroundPromotionV1(entry, claim.token, process.pid, 2)).toBe(false); } finally { holder.close(); }
  expect(claimBackgroundPromotionV1(entry, 3).status).toBe("joined");
  expect(claimBackgroundPromotionV1(entry, sealedPolicyV1.light.refreshDebounceMilliseconds + 2).status).toBe("claimed");
});

test("concurrent processes admit at most one claim", async () => {
  const root = join(import.meta.dir, "🗑️generated", crypto.randomUUID());
  const promotion = pathToFileURL(join(import.meta.dir, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts")).href;
  const sealed = pathToFileURL(join(import.meta.dir, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts")).href;
  const script = `import {claimBackgroundPromotionV1} from ${JSON.stringify(promotion)}; import {sealedEntryOfV1} from ${JSON.stringify(sealed)}; const result=claimBackgroundPromotionV1(sealedEntryOfV1(${JSON.stringify(root)},"tool.ts"),Date.now()); console.log(result.status); await Bun.sleep(1000);`;
  const children = Array.from({ length: 6 }, () => Bun.spawn([process.execPath, "-e", script], { stdout: "pipe", stderr: "pipe" }));
  const results = await Promise.all(children.map(async child => ({ out: (await new Response(child.stdout).text()).trim(), error: await new Response(child.stderr).text(), code: await child.exited })));
  expect(results.map(result => result.error)).toEqual(Array(6).fill(""));
  expect(results.map(result => result.code)).toEqual(Array(6).fill(0));
  expect(results.filter(result => result.out === "claimed")).toHaveLength(1);
  expect(results.every(result => ["claimed", "joined", "busy"].includes(result.out))).toBe(true);
});
