import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";

const [native, retained, area, source, nativeStore] = process.argv.slice(2);
if (!native || !retained || !area || !source || !nativeStore) throw Error("Expected both frontends, proof area, fixture and native receipts");
mkdirSync(area, {recursive: true});
const shared = join(area, "receipt-store");
const invalidArtifact = JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/🛠️cpp/🏃️execution/🧪️tests/🔁️run.json", "utf8")).invalidArtifact;
const suite = [
  ["retained-from-native", retained, nativeStore, 2],
  ["retained-cold", retained, shared, 0],
  ["native-from-retained", native, shared, 2],
  ["retained-repaired-interface", retained, shared, 1],
] as const;
const canonical = ({milliseconds: _elapsed, ...rest}: Record<string, unknown>) => Object.fromEntries(Object.keys(rest).sort().map(key => [key, rest[key]]));
let reference: unknown;
let libraryReceiptPath = "";
for (const [name, executable, store, expected] of suite) {
  if (name === "retained-repaired-interface") {
    const receipt = JSON.parse(readFileSync(libraryReceiptPath, "utf8"));
    writeFileSync(libraryReceiptPath, JSON.stringify({...receipt, artifact: JSON.stringify(invalidArtifact)}));
  }
  const start = performance.now();
  const child = Bun.spawn([executable, "units", "run", "--for=cpp", "--root", source, "--only=cpp:front", "--concurrency=2", "--receipts", store, "--json"], {
    env: {...process.env, SEMIO_LANGUAGE: "en", SEMIO_REPO_PROFILE: "1", SEMIO_SOURCE_SNAPSHOT_MODE: "off", SEMIO_TOOL_REPO: executable},
    stdout: "pipe", stderr: "pipe", timeout: 240_000,
  });
  const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  writeFileSync(join(area, name + ".log"), stderr);
  if (code !== 0 || stderr.includes("units.native-cpp-run.served") !== (executable === native)) throw Error(stderr.slice(-7000));
  const result = JSON.parse(stdout);
  if (result.hit !== expected || result.ran !== 2 - expected || result.failed || result.blocked || result.cancelled) throw Error(stdout);
  if (expected === 2 && stderr.includes("units.native-cpp-exec.registered-tool")) throw Error("A settled cache hit reached the compiler");
  if (name === "retained-repaired-interface" && (result.units[0].status !== "ran" || result.units[1].status !== "hit")) throw Error(stdout);
  const paths = result.units.map(({key}: {key: string}) => join(store, "receipts", key.slice(0, 2), key + ".json"));
  libraryReceiptPath = paths[0];
  const receipts = paths.map((path: string) => canonical(JSON.parse(readFileSync(path, "utf8"))));
  if (typeof receipts[0]?.artifact !== "string" || receipts[1]?.artifact !== undefined) throw Error("C++ receipts carry the wrong artifact");
  if (reference && JSON.stringify(receipts) !== JSON.stringify(reference)) throw Error("Canonical receipts differ across frontends");
  reference = receipts;
  console.log(JSON.stringify({name, milliseconds: Math.round(performance.now() - start), hit: result.hit, ran: result.ran, keys: receipts.map((receipt: Record<string, unknown>) => receipt.key)}));
}
