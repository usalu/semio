/** 🧰 Verifies the active native runtime contains the reviewed batch stage and landing contract. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const build = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const implementation = join(root, ".🧬semio", "🦑️repo", "⚡️cache", "implementation", "421345dbf2f90e64");
const reviewed = "bf5dd4e1701d017239cc7e812c5121c54ca48af65887ef1614e079a1ee5a3b40";
const contract = /\/🚉️land\/(?:🟦️\.ts|🧬️schema\/🔣️\.json|🧺️batch\/🟦️\.ts|🧭️flow\/🟦️\.ts|🎭️stage-run\/(?:🟦️\.ts|🔒️lock\/🟦️\.ts|⌨️command\/🟦️\.ts|🧺️batch-input\/🟦️\.ts|🧬️schema\/🔣️\.json|📖️texts\/🔣️\.json))$/u;
const sha = (data: Uint8Array) => Bun.SHA256.hash(data, "hex");

type Manifest = { entry: string; files: Array<{ path: string; sha256: string }> };
function readManifest(name: string): Manifest {
  return JSON.parse(readFileSync(join(implementation, name), "utf8"));
}

const status = Bun.spawnSync({ cmd: ["repo", "fleet", "status", "--json", "--section=sealed"], cwd: root, stdout: "pipe", stderr: "inherit", timeout: 8000 });
if (status.exitCode !== 0) throw new Error("Cannot verify the active native runtime seal");
const parsed = JSON.parse(status.stdout.toString());
const entry = parsed.sections?.sealed?.entries?.find((row: { entry: string }) => row.entry === "⌨️command/⚙️runtime");
const prefix = entry?.digest;
if (typeof prefix !== "string" || !/^[a-f0-9]{12}$/u.test(prefix) || parsed.sections.sealed.mode !== "sealed") {
  throw new Error("Native runtime seal is missing");
}
const manifests = readdirSync(implementation).filter(name => /^([a-f0-9]{64})\.json$/u.test(name) && name.startsWith(prefix));
if (manifests.length !== 1) throw new Error("Native runtime seal is ambiguous");
const current = readManifest(manifests[0]!);
const baseline = readManifest(reviewed + ".json");
if (current.entry !== build + "/⌨️command/⚙️runtime/🟦️.ts" || current.entry !== baseline.entry) {
  throw new Error("Wrong managed runtime manifest");
}
const expected = baseline.files.filter(row => contract.test(row.path));
if (expected.length !== 10 || expected.some(row => current.files.find(file => file.path === row.path)?.sha256 !== row.sha256
    || sha(readFileSync(join(root, row.path))) !== row.sha256)) {
  throw new Error("Native batch stage or landing contract moved");
}
console.log(JSON.stringify({ runtime: manifests[0]!.slice(0, -5), checked: expected.length }));
