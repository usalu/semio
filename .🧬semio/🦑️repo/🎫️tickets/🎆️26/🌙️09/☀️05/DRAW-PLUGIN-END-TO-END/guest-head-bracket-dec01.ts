/** 🧾️ Brackets the registered Draw Wasmtime guest owner with the intended model head and receipt identity. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { componentModelLayoutV1, readComponentModelHeadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
const [expected, label = "guest-instance-dec01"] = Bun.argv.slice(2);
if (!/^[0-9a-f]{64}$/.test(expected ?? "")) throw Error("Expected exact component SHA-256");
if (!/^[a-z0-9-]{1,36}$/.test(label)) throw Error("Expected a short log label");
const root = process.cwd(), ticket = import.meta.dir, generated = join(ticket, "🗑️generated");
const cratePath = "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust";
const layout = componentModelLayoutV1(resolve(repositoryCachePartitionRootDataV1(root, "products")), { version: 1, mode: "prototype", pluginId: "draw", cratePath });
async function snapshot() {
 const head = readComponentModelHeadV1(JSON.parse(await readFile(layout.head, "utf8")));
 const dir = join(layout.directory, head.generation), receiptText = await readFile(join(dir, "🧾️receipt.json")), receipt = JSON.parse(receiptText.toString("utf8"));
 const hash = createHash("sha256");
 let bytes = 0;
 for await (const chunk of createReadStream(join(dir, "📦️component.wasm"))) { hash.update(chunk); bytes += chunk.length; }
 const sha = hash.digest("hex");
 if (sha !== expected || receipt.wasmSha256 !== sha || receipt.wasmBytes !== bytes) throw Error(`Draw model head differs from expected ${expected}`);
 return { generation: head.generation, sha, bytes, receiptSha256: createHash("sha256").update(receiptText).digest("hex"), semantic: receipt.semanticDescriptorSha256 };
}
const before = await snapshot();
const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "draw-native-dev.ts"), generated, label, "🌎️hub/🧩️compositions/🖍️draw/📦️packages/🦀️rust/📜️script.ts", "guest-instance-check"], { cwd: root, env: process.env, stdout: "inherit", stderr: "inherit" });
const interrupt = () => child.kill("SIGINT"); process.once("SIGINT", interrupt); process.once("SIGTERM", interrupt);
const code = await child.exited; process.off("SIGINT", interrupt); process.off("SIGTERM", interrupt);
const after = await snapshot();
if (JSON.stringify(before) !== JSON.stringify(after)) throw Error("Draw model head changed during guest verification");
console.log(JSON.stringify({ before, after, status: code === 0 ? "passed" : "failed", exitCode: code }));
if (code !== 0) throw Error(`Draw guest owner exited ${code}`);
