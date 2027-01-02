/** 🌡️ Reports which observed inputs require a new managed native Raster descriptor emitter. */
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { staleDescriptorEmitterInputsV1, staleDescriptorEmitterCargoInputsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts";
import { decodeCargoProvenanceV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
const [requested, compilation] = process.argv.slice(2);
if (!requested || !compilation) throw Error("Source root and existing publication compilation required");
const source = resolve(requested), directory = resolve(compilation);
const receipt = await readFile(join(directory, "receipt.json"), "utf8");
const index = JSON.parse(await readFile(join(directory, "index.json"), "utf8")) as {
    origin: { cargoHome: string }; files: { path: string }[];
};
const files = new Map(index.files.map(({ path }) => [path, { path: join(directory, path) }]));
const [compiler, cargo] = await Promise.all([
    staleDescriptorEmitterInputsV1(receipt, source, undefined, process.cwd()),
    staleDescriptorEmitterCargoInputsV1(decodeCargoProvenanceV1(receipt), source, { origin: index.origin, files }, undefined, process.cwd()),
]);
console.log(JSON.stringify({ compiler, cargo }, null, 2));
