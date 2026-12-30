/** 🕸️ Checks literal Vite module edges through the receipt-pinned Pages stand-in. */
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { init, parse as parseModules } from "es-module-lexer";
import { parse as parseHtml } from "parse5";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { serveFlowSiteV1 } from "./serve.ts";

type Entry = Readonly<{ path: string; bytes: number; sha256: string }>;
type Node = { tagName?: string; attrs?: { name: string; value: string }[]; childNodes?: Node[]; content?: Node };
type Edge = Readonly<{ from: string; to: string; kind: "static" | "dynamic" }>;

/** 🏷️ Finds real module entries, including the publication's inert startup templates. */
function htmlEntries(html: string): { roots: string[]; inlineModules: number; base: string | undefined } {
  const found: string[] = [];
  let inlineModules = 0, base: string | undefined;
  const visit = (node: Node) => {
    const attrs = new Map(node.attrs?.map(({ name, value }) => [name.toLowerCase(), value]) ?? []);
    if (node.tagName === "base" && base === undefined) base = attrs.get("href");
    if (node.tagName === "script" && attrs.get("type")?.toLowerCase() === "module") { if (attrs.get("src")) found.push(attrs.get("src")!); else inlineModules++; }
    if (node.tagName === "link" && attrs.get("rel")?.toLowerCase().split(/\s+/u).includes("modulepreload") && attrs.get("href")) found.push(attrs.get("href")!);
    for (const child of node.childNodes ?? []) visit(child);
    if (node.content) visit(node.content);
  };
  visit(parseHtml(html) as Node);
  return { roots: found, inlineModules, base };
}

/** 🔎️ Checks only emitted literal module imports. Unresolved dynamic expressions are reported explicitly. */
export async function inspectLiteralAssetGraphV1(origin: URL, release: string, entries: readonly Entry[]) {
  if (!/^[a-f0-9]{12}$/u.test(release)) throw new Error("Exact current release required");
  const files = new Map(entries.map(row => [row.path, row]));
  if (files.size !== entries.length) throw new Error("Distinct receipt paths required");
  const failures: string[] = [], edges: Edge[] = [], unresolvedDynamic: { from: string; offset: number }[] = [], modules: string[] = [];
  const prefix = `/r/${release}/`;
  const pathOf = (url: URL) => {
    if (url.origin !== origin.origin || !url.pathname.startsWith(prefix) || /%(?:2f|5c)/iu.test(url.pathname)) throw new Error(`Not a same-release URL: ${url.href}`);
    return decodeURIComponent(url.pathname).slice(1);
  };
  const fetchFile = async (url: URL, path: string, text = true) => {
    const row = files.get(path); if (!row) throw new Error(`Not in candidate receipt: ${path}`);
    const response = await fetch(url, { redirect: "error" });
    if (!response.ok) throw new Error(`HTTP ${response.status}: ${url.pathname}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    if (bytes.length !== row.bytes || createHash("sha256").update(bytes).digest("hex") !== row.sha256) throw new Error(`HTTP bytes differ from receipt: ${path}`);
    return { text: text ? new TextDecoder("utf-8", { fatal: true }).decode(bytes) : "", type: response.headers.get("content-type") ?? "" };
  };
  const index = await fetchFile(new URL("/", origin), "index.html");
  if (!index.type.toLowerCase().includes("text/html")) throw new Error("Entry page is not served as HTML");
  const { roots, inlineModules, base } = htmlEntries(index.text), queue: URL[] = [], seen = new Set<string>();
  if (base !== undefined) failures.push("HTML base element requires separate URL resolution review");
  if (!roots.length) failures.push("Root HTML has no external module entries");
  for (const raw of roots) try { const url = new URL(raw, origin); pathOf(url); queue.push(url); } catch (error) { failures.push(String(error)); }
  await init;
  for (let cursor = 0; cursor < queue.length; cursor++) {
    const url = queue[cursor]!, key = url.href;
    if (seen.has(key)) continue;
    seen.add(key);
    try {
      const path = pathOf(url);
      if (!/\.(?:m?js)$/iu.test(url.pathname)) throw new Error(`Not a JavaScript module: ${url.pathname}`);
      const file = await fetchFile(url, path);
      if (!/(?:java|ecma)script/iu.test(file.type)) throw new Error(`JavaScript MIME required: ${path} (${file.type})`);
      modules.push(path);
      for (const item of parseModules(file.text)[0]) {
        if (item.d === -2) continue;
        if (item.n === undefined) { if (item.d >= 0) unresolvedDynamic.push({ from: path, offset: item.s }); else throw new Error(`Unresolved static import: ${path}`); continue; }
        if (!/^(?:\.{1,2}\/|\/)/u.test(item.n)) throw new Error(`Bare or external import: ${path}: ${item.n}`);
        const target = new URL(item.n, url), targetPath = pathOf(target);
        edges.push({ from: path, to: targetPath, kind: item.d < 0 ? "static" : "dynamic" });
        queue.push(target);
      }
    } catch (error) { failures.push(String(error)); }
  }
  const directWasm: string[] = [], wasmFailures: string[] = [];
  for (const row of entries.filter(row => row.path.startsWith(prefix.slice(1)) && row.path.toLowerCase().endsWith(".wasm"))) {
    try {
      const url = new URL("/" + row.path.split("/").map(encodeURIComponent).join("/"), origin);
      if (pathOf(url) !== row.path) throw new Error(`Noncanonical Wasm path: ${row.path}`);
      const file = await fetchFile(url, row.path, false);
      if (!/^application\/wasm(?:\s*;|$)/iu.test(file.type)) throw new Error(`Wasm MIME required: ${row.path} (${file.type})`);
      directWasm.push(row.path);
    } catch (error) { wasmFailures.push(String(error)); }
  }
  return { literalGraphPassed: failures.length === 0, directWasmHttpStatus: wasmFailures.length ? "failed" : directWasm.length ? "passed" : "none-listed", roots, inlineModules, modules, edges, unresolvedDynamic, directWasm, failures, wasmFailures, limitation: "Only emitted external literal JS imports and HTTP delivery of receipt-listed direct .wasm files were checked; inline modules, unresolved dynamic imports, workers, CSS, runtime fetches, packed cores and WebAssembly execution are not proved." };
}

if (import.meta.main) {
  const [candidate, digest, ...extra] = process.argv.slice(2);
  if (!candidate || !/^[a-f0-9]{64}$/u.test(digest ?? "") || extra.length) throw new Error("Usage: asset-graph.ts <candidate> <receipt-sha256>");
  const checked = await readSitePromotionCandidateV1(candidate, digest!);
  if (!checked.release) throw new Error("Versioned candidate required");
  const output = join(import.meta.dir, "..", "🗑️generated", "asset-graph"); await mkdir(output, { recursive: true });
  const reportRoot = await mkdtemp(join(output, `${checked.release}-`));
  const server = await serveFlowSiteV1(candidate, 0, new Map(checked.files.map(row => [row.path, row.sha256])));
  try {
    const report = await inspectLiteralAssetGraphV1(server.origin, checked.release, checked.files);
    const unchanged = createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex") === digest;
    const path = join(reportRoot, "asset-graph.json");
    await writeFile(path, JSON.stringify({ kind: "literal-asset-graph-diagnostic", candidate, release: checked.release, receiptSha256: digest, receiptUnchanged: unchanged, ...report }, null, 2) + "\n");
    console.log(`Literal asset graph ${report.literalGraphPassed && report.directWasmHttpStatus !== "failed" && unchanged ? "passed" : "failed"}: ${path}`);
    if (!report.literalGraphPassed || report.directWasmHttpStatus === "failed" || !unchanged) process.exitCode = 1;
  } finally { await server.close(); }
}
