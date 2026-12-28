import { createHash } from "node:crypto";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { StaticSiteReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import rules from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📏️rules/🔣️.json" with { type: "json" };

const notice = "THIRD-PARTY-NOTICES.txt";
const status = (path: string) => lstat(path).catch(error => { if (error.code === "ENOENT") return undefined; throw error; });

/** 📜️ Carries an owned notice into the candidate when the new distribution supplies none. */
export async function preservePagesNotice(packed: string, target: string, host: string, baseline?: StaticSiteReceipt): Promise<void> {
  const candidate = join(packed, notice), existing = join(target, notice);
  const candidateStatus = await status(candidate);
  if (candidateStatus) {
    if (!candidateStatus.isFile()) throw new Error("The new third-party notice is not a regular file");
    return;
  }
  const existingStatus = await status(existing);
  if (!existingStatus) return;
  if (!existingStatus.isFile()) throw new Error("The existing third-party notice is not a regular file");
  const evidence = baseline ?? await readFile(join(target, rules.receipt), "utf8").then(text => JSON.parse(text), error => { if (error.code === "ENOENT") return undefined; throw error; });
  const row = evidence?.files?.filter((file: {path: string}) => file.path === notice);
  const bytes = await readFile(existing);
  if (evidence?.version !== 1 || evidence.host !== host || row?.length !== 1 || row[0].bytes !== bytes.length || row[0].sha256 !== createHash("sha256").update(bytes).digest("hex")) throw new Error("The existing third-party notice is not verified by the publication receipt");
  await writeFile(candidate, bytes, { flag: "wx" });
}
