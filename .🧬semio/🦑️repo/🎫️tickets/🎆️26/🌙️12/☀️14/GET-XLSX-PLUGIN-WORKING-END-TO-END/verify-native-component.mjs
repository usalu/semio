import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const [packageName, artifactFile, cargoOutput] = process.argv.slice(2);
const artifact = resolve(artifactFile);
const library = packageName.replaceAll("-", "_");
const records = (await readFile(cargoOutput, "utf8"))
  .split("\n")
  .filter(line => line.startsWith("{"))
  .map(line => JSON.parse(line));

if (!records.some(record => record.reason === "build-finished" && record.success === true)) {
  throw Error("Cargo did not finish building the component");
}
const outputs = records.filter(record =>
  record.reason === "compiler-artifact" &&
  record.target.name === library &&
  record.target.crate_types.includes("cdylib") &&
  record.filenames.some(filename => resolve(filename) === artifact)
);
if (outputs.length !== 1) throw Error("Cargo did not identify the expected component output");

const bytes = await readFile(artifact);
const componentHeader = Buffer.from([0, 97, 115, 109, 13, 0, 1, 0]);
if (!bytes.subarray(0, componentHeader.length).equals(componentHeader)) {
  throw Error("Cargo output is not a WebAssembly component");
}
console.log(JSON.stringify({
  package: packageName,
  cargoPackageId: outputs[0].package_id,
  fresh: outputs[0].fresh,
  artifact,
  bytes: bytes.length,
  sha256: createHash("sha256").update(bytes).digest("hex"),
}));
