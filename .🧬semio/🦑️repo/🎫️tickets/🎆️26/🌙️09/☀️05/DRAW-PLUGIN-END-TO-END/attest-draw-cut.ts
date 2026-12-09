/** 📸️ Attests Draw browser journeys against a held source cut and its own products. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🟦️.ts";
import { sourceCutProductsRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import { builtPluginModulesRootIn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { componentModelLayoutV1, readComponentModelHeadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "@semio-tech/plugin-registry/catalog-verification/descriptor-pair";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";

const [run, cutRoot, digest, pin, origin] = Bun.argv.slice(2);
if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(run ?? "") || !cutRoot || !/^[a-f0-9]{64}$/.test(digest ?? "") || !/^[a-f0-9]{64}$/.test(pin ?? "") || !origin) throw Error("Expected run, held cut root, cut digest, component SHA and origin");
const base = new URL(origin); if (!/^https?:$/.test(base.protocol) || base.pathname !== "/" || base.search || base.hash) throw Error("Expected root HTTP origin");
const root = process.cwd(), ticket = import.meta.dir, generated = join(ticket, "🗑️generated"), identity = { version: 1 as const, sourceDigest: digest! };
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(root, "tools", "ms-playwright");
const products = sourceCutProductsRootV1(repositoryCachePartitionRootDataV1(root, "products"), identity), modules = join(builtPluginModulesRootIn(root, "prototype", identity), "🖍️draw");
const layout = componentModelLayoutV1(products, { version: 1, mode: "prototype", pluginId: "draw", cratePath: "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust" });
const report: { status: string; digest: string; pin: string; checkpoints: unknown[]; journeys: unknown[]; error?: string } = { status: "running", digest: digest!, pin: pin!, checkpoints: [], journeys: [] };
const reportPath = join(generated, `cut-attestation-${run}.json`), signal = new AbortController();
const stop = () => signal.abort(); process.once("SIGINT", stop); process.once("SIGTERM", stop);
const save = () => writeFile(reportPath, JSON.stringify(report, null, 2) + "\n");
const hash = async (path: string) => { const result = createHash("sha256"); for await (const chunk of createReadStream(path, { signal: signal.signal })) result.update(chunk); return result.digest("hex"); };
async function command(args: string[]) { signal.signal.throwIfAborted(); const child = Bun.spawn(["repo", ...args], { cwd: root, stdout: "pipe", stderr: "pipe" }); const cancel = () => child.kill("SIGTERM"); signal.signal.addEventListener("abort", cancel, { once: true }); try { const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]); signal.signal.throwIfAborted(); if (code !== 0) throw Error(`Command failed (${code}): ${err || out}`); return out; } finally { signal.signal.removeEventListener("abort", cancel); } }
const tool = ["tools", "exec", "--light", "bun", "--"], launcher = join(ticket, "draw-native-dev.ts"), draw = "✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts";
try {
 await save();
 await withExistingCheckoutSnapshotV1(root, resolve(cutRoot!), signal.signal, async snapshot => {
  if (snapshot.digest !== digest) throw Error("Held cut digest differs");
  const head = readComponentModelHeadV1(JSON.parse(await readFile(layout.head, "utf8"))), model = join(layout.directory, head.generation);
  const checkpoint = async (name: string, previous?: string) => {
   signal.signal.throwIfAborted();
   const current = readComponentModelHeadV1(JSON.parse(await readFile(layout.head, "utf8"))); if (current.generation !== head.generation) throw Error("Cut model head changed");
   for (const directory of [model, modules]) if (readComponentSourceVerdictV1(directory, snapshot.root).kind !== "current") throw Error("Cut component source is not current");
   const modelReceipt = JSON.parse(await readFile(join(model, "🧾️receipt.json"), "utf8")), browserReceipt = JSON.parse(await readFile(join(modules, "🧾️receipt.json"), "utf8"));
   if (modelReceipt.wasmSha256 !== pin || await hash(join(model, "📦️component.wasm")) !== pin || JSON.stringify(modelReceipt) !== JSON.stringify(browserReceipt)) throw Error("Cut component receipt differs");
   const authored = join(snapshot.root, "🌎️hub/🧩️compositions/🖍️draw/🧩️component"), json = await readFile(join(model, "🔣️.json")), pack = await readFile(join(model, "🛂️.descriptor.semio"));
   if (!json.equals(await readFile(join(authored, "🔣️.json"))) || !pack.equals(await readFile(join(authored, "🛂️.descriptor.semio")))) throw Error("Cut authored descriptor differs");
   const pair = verifySemanticDescriptorPairBytesV1(json, pack), deployed = finalizePluginDescriptor(pack, "draw");
   if (pair.pluginId !== "draw" || pair.semanticSha256 !== modelReceipt.semanticDescriptorSha256 || !Buffer.from(deployed.json).equals(await readFile(join(modules, "🔣️.json"))) || !Buffer.from(deployed.pack).equals(await readFile(join(modules, "🛂️.descriptor.semio")))) throw Error("Cut semantic descriptor differs");
   const receiptUrl = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), base), response = await fetch(receiptUrl, { signal: AbortSignal.any([signal.signal, AbortSignal.timeout(15000)]), cache: "no-store" });
   if (!response.ok || JSON.stringify(await response.json()) !== JSON.stringify(browserReceipt)) throw Error("Served receipt differs from cut publication");
   const cores = []; for (const name of ["semio_hub_draw_component.core.wasm", "semio_hub_draw_component.core2.wasm", "semio_hub_draw_component.core3.wasm"]) { const url = new URL(["🔌️plugin-modules", "🖍️draw", name].map(encodeURIComponent).join("/"), base).href, answer = await fetch(url, { signal: AbortSignal.any([signal.signal, AbortSignal.timeout(120000)]), cache: "no-store" }); if (!answer.ok || !answer.body) throw Error(`Core HTTP ${answer.status}`); const digest = createHash("sha256"); let bytes = 0; for await (const chunk of answer.body) { bytes += chunk.length; digest.update(chunk); } const sha256 = digest.digest("hex"); if (sha256 !== await hash(join(modules, name))) throw Error(`Served core differs: ${name}`); cores.push({ name, bytes, sha256, url }); }
   const encoded = JSON.stringify(cores); if (previous && previous !== encoded) throw Error("Served cores changed"); report.checkpoints.push({ name, generation: head.generation, sourceTreeDigest: modelReceipt.sourceTreeDigest, semantic: modelReceipt.semanticDescriptorSha256, cores }); await save(); return encoded;
  };
  let baseline = await checkpoint("before");
  for (const role of ["editor", "viewer"]) for (const locale of ["en", "de"]) {
   const output = join(generated, `cut-${run}-${role}-${locale}`);
   if (role === "editor") await command([...tool, launcher, generated, `cut-${run}-${locale}`, draw, "browser-acceptance", "--serve", origin!, "--locale", locale, "--output", output]);
   else await command(["tools", "exec", "--light", "node", "--", join(ticket, "viewer-journey-26.mjs"), origin!, locale, output, pin!, baseline]);
   report.journeys.push({ role, locale, output, result: "passed" }); baseline = await checkpoint(`${role}-${locale}-after`, baseline);
  }
 });
 report.status = "passed";
} catch (error) { report.status = "failed"; report.error = String(error); process.exitCode = 1; } finally { await save(); process.off("SIGINT", stop); process.off("SIGTERM", stop); }
