/** 🧾 Records the finished release NodeGraph package for the Forms build coordinator. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { waitForGraphReceiptV1 } from "./graph-custody.ts";

const [id, ...extra] = process.argv.slice(2);
if (!id || extra.length || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id)) throw Error("Exact NodeGraph run id required");
const control = new AbortController();
const signal = control.signal;
process.once("SIGINT", () => control.abort());
process.once("SIGTERM", () => control.abort());

await waitForGraphReceiptV1(process.cwd(), id, signal);

const output = join(import.meta.dir, "🗑️generated");
await mkdir(output, {recursive: true});
await writeFile(join(output, "graph-deadline.txt"), id + "\n", {flag: "wx", signal});
console.log(`Verified and recorded the release NodeGraph package from ${id}`);
