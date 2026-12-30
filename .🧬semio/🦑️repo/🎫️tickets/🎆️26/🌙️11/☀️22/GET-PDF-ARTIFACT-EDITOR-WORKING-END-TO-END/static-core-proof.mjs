import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, readdir, stat, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { pathToFileURL } from "node:url";
import { createGunzip } from "node:zlib";

export const staticCoreDirectory = "/🔌️plugin-modules/📘️stdio-pdf";
const editor = "semio_hub_stdio_pdf_1_7_editor_prototype_component";
const core = new RegExp(`^${editor}\\.core(?:[0-9]+)?\\.wasm(?:\\.gz\\.bin)?$`, "u");

async function digest(file, compressed = false) {
  const hash = createHash("sha256");
  let bytes = 0;
  const consume = async source => {
    for await (const chunk of source) {
      hash.update(chunk);
      bytes += chunk.length;
    }
  };
  if (compressed) await pipeline(createReadStream(file), createGunzip(), consume);
  else await consume(createReadStream(file));
  return { sha256: hash.digest("hex"), bytes };
}

/** 🪶️ Rebuilds the delivered component from the linked one: the same sections in the same order, without debug sections and symbol names of core modules. @see https://webassembly.github.io/spec/core/appendix/custom.html */
export function deliveredComponent(linked) {
  const unsigned = at => {
    let value = 0, scale = 1, next = at, byte;
    do { byte = linked[next++]; value += (byte & 127) * scale; scale *= 128; } while (byte & 128);
    return { value, next };
  };
  const encoded = value => {
    const bytes = [];
    for (let rest = value; ; rest = Math.floor(rest / 128)) {
      if (rest < 128) { bytes.push(rest); return Buffer.from(bytes); }
      bytes.push(rest % 128 | 128);
    }
  };
  const module = (from, to) => {
    const component = linked[from + 4] === 13, kept = [linked.subarray(from, from + 8)];
    for (let at = from + 8; at < to;) {
      const size = unsigned(at + 1), end = size.next + size.value;
      if (component && (linked[at] === 1 || linked[at] === 4)) {
        const inner = module(size.next, end);
        kept.push(linked.subarray(at, at + 1), encoded(inner.reduce((sum, part) => sum + part.length, 0)), ...inner);
      } else {
        const label = linked[at] === 0 && !component ? unsigned(size.next) : null;
        const name = label ? linked.toString("utf8", label.next, label.next + label.value) : "";
        if (name !== "name" && !name.startsWith(".debug")) kept.push(linked.subarray(at, end));
      }
      at = end;
    }
    return kept;
  };
  const hash = createHash("sha256");
  let bytes = 0;
  for (const part of module(0, linked.length)) { hash.update(part); bytes += part.length; }
  return { sha256: hash.digest("hex"), bytes };
}

/** 🔗️ Binds the served PDF cores to the completed Cargo capture and freshly staged module. */
export async function makeStaticCoreProof(capture, staged, site) {
  const capturedBytes = await readFile(capture);
  const compiled = JSON.parse(capturedBytes);
  if (compiled.schema !== "semio.cargo.capture/v1" || compiled.exit?.status !== 0) throw new Error("The release requires a successful Cargo capture");
  const receiptBytes = await readFile(compiled.receipt.path);
  if (createHash("sha256").update(receiptBytes).digest("hex") !== compiled.receipt.sha256) throw new Error("Cargo receipt changed");
  const receipt = JSON.parse(receiptBytes);
  const targets = receipt.units.filter(unit => unit.message?.reason === "compiler-artifact" && unit.message?.target?.name === editor);
  const artifacts = targets.flatMap(target => target.artifacts.map(artifact => ({ path: receipt.strings[artifact.path], sha256: artifact.sha256 })))
    .filter(artifact => typeof artifact.path === "string" && basename(artifact.path) === editor + ".wasm");
  if (targets.length !== 1 || artifacts.length !== 1 || !targets[0].message.filenames.includes(artifacts[0].path)) throw new Error("Missing unique PDF editor compiler artifact");
  const extracted = await digest(artifacts[0].path);
  if (extracted.sha256 !== artifacts[0].sha256) throw new Error("Captured PDF component changed");
  const delivered = deliveredComponent(await readFile(artifacts[0].path));
  const sourceReceipt = await readFile(join(staged, "🧾️receipt.json"));
  const declared = JSON.parse(sourceReceipt);
  const transpilation = JSON.parse(await readFile(join(staged, "🧾️transpile.json"), "utf8"));
  if (
    declared.schema !== "semio.plugin.component-receipt/v1" || declared.pluginId !== "stdio-pdf" ||
    declared.profile !== "prototype" || declared.wasmSha256 !== delivered.sha256 ||
    declared.wasmBytes !== delivered.bytes || transpilation.rawComponentSha256 !== delivered.sha256 ||
    transpilation.componentReceiptSha256 !== createHash("sha256").update(sourceReceipt).digest("hex")
  ) throw new Error("The staging receipts do not bind this editor component");
  if (!(await stat(join(site, "index.html"))).isFile()) throw new Error("The static editor index is missing");
  const siteModule = join(site, staticCoreDirectory.slice(1));
  const rawNames = (await readdir(staged)).filter(name => core.test(name) && name.endsWith(".wasm")).sort();
  const servedNames = (await readdir(siteModule)).filter(name => core.test(name)).sort();
  if (!rawNames.length || rawNames.length !== servedNames.length) throw new Error("The staged and served PDF core sets differ");
  const files = {};
  for (const name of servedNames) {
    const raw = name.replace(/\.gz\.bin$/u, "");
    if (!rawNames.includes(raw) || Object.values(files).some(entry => entry.raw === raw)) throw new Error("The served core set is ambiguous");
    const file = join(siteModule, name);
    const original = await digest(join(staged, raw));
    const delivery = await digest(file);
    const decoded = name === raw ? delivery : await digest(file, true);
    if (decoded.sha256 !== original.sha256 || decoded.bytes !== original.bytes) throw new Error(`The served core differs from staging: ${name}`);
    files[name] = { ...delivery, raw, stagedSha256: original.sha256 };
  }
  return { schema: "semio.pdf.pages-core-proof/v1", captureSha256: createHash("sha256").update(capturedBytes).digest("hex"), componentSha256: delivered.sha256, linkedSha256: extracted.sha256, directory: staticCoreDirectory, files };
}

/** 🧾️ Validates the exact network proof before opening a browser. */
export function readStaticCoreProof(proof) {
  const sha = value => typeof value === "string" && /^[0-9a-f]{64}$/u.test(value);
  if (proof?.schema !== "semio.pdf.pages-core-proof/v1" || !sha(proof.captureSha256) || !sha(proof.componentSha256) ||
      proof.directory !== staticCoreDirectory || !proof.files || Array.isArray(proof.files)) throw new Error("Invalid static editor proof");
  const entries = Object.entries(proof.files);
  if (!entries.length || entries.some(([name, artifact]) => !core.test(name) || !Number.isSafeInteger(artifact?.bytes) ||
      artifact.bytes < 8 || !sha(artifact.sha256) || !sha(artifact.stagedSha256) || artifact.raw !== name.replace(/\.gz\.bin$/u, "")) ||
      new Set(entries.map(([, artifact]) => artifact.raw)).size !== entries.length) {
    throw new Error("Invalid static editor core list");
  }
  return {
    component: proof.componentSha256,
    directory: proof.directory,
    sizes: new Map(entries.map(([name, artifact]) => [name, artifact.bytes])),
    hashes: Object.fromEntries(entries.map(([name, artifact]) => [name, artifact.sha256])),
  };
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [capture, staged, site, output] = process.argv.slice(2);
  if (!capture || !staged || !site || !output) throw new Error("Usage: static-core-proof.mjs <capture> <staged module> <audited site> <output>");
  const proof = await makeStaticCoreProof(capture, staged, site);
  await writeFile(output, JSON.stringify(proof, null, 2) + "\n", { flag: "wx" });
  console.log(`Bound ${Object.keys(proof.files).length} served PDF cores to ${proof.componentSha256}`);
}
