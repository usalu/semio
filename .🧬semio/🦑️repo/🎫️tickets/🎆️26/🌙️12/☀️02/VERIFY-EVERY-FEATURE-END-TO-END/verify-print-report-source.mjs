import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
  printCompilerName,
  printSourceReferenceMapV1,
  printSourceReferenceTextV1,
} from "../../../../../../../🧰️framework/🛍️products/📓️print/🔨️modules/📥️source-staging/🟦️.ts";

const root = new URL("../../../../../../../🧰️framework/🛍️products/📓️print/", import.meta.url);
const target = new URL("./🗑️generated/print-report-pass/", import.meta.url);
const report = "🧾️template/📋️report/";
const inputs = [
  report + "📋️report.tex",
  report + "🧩️report.content.tex",
  report + "📎️report.appendix.tex",
  report + "📚️references.bib",
  "🖼️assets/🎞️demo-strip.png",
];
const references = printSourceReferenceMapV1(inputs);
const hashes = {};
for (const input of inputs) {
  const raw = await readFile(new URL(input, root));
  const projected = new URL(input.split("/").map(printCompilerName).join("/"), target);
  const body = /\.(?:tex|bib)$/u.test(input)
    ? printSourceReferenceTextV1(new TextDecoder("utf-8", { fatal: true }).decode(raw), references)
    : raw;
  await mkdir(dirname(fileURLToPath(projected)), { recursive: true });
  await writeFile(projected, body);
  hashes[input] = createHash("sha256").update(raw).digest("hex");
}
await writeFile(new URL("inputs.json", target), JSON.stringify(hashes, null, 2));
