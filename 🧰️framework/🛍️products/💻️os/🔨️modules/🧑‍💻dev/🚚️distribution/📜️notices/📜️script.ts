import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { releaseSiteV1 } from "../🏷️release/🟦️.ts";
import { collectReleaseNoticesV1 } from "./🚪️collect/🟦️.ts";

const variant = process.env.SEMIO_RELEASE_VARIANT ?? "draw";
const output = process.argv[2] ?? join(await mkdtemp(join(tmpdir(), "semio-notices-")), "rows");
const notices = await collectReleaseNoticesV1(process.cwd(), output, variant, releaseSiteV1(variant).components);
await writeFile(join(output, "LICENSES.txt"), (await Promise.all(notices.rows.map(async row => `==== ${row.title} ====\n\n${await readFile(row.file, "utf8")}`))).join("\n\n"));
console.log(`[notices] ${notices.rows.length} notices in ${join(output, "LICENSES.txt")}`);
for (const line of notices.copyleft) console.log(`[notices] copyleft or unclear: ${line}`);
for (const line of notices.problems) console.log(`[notices] PROBLEM: ${line}`);
process.exit(notices.problems.length ? 1 : 0);
