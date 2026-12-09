import { join, resolve } from "node:path";
import { mkdir, readFile, rm } from "node:fs/promises";
import { createHash } from "node:crypto";

const workspace = process.cwd();
const publication = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"));
const routing = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const source = resolve(process.argv[2]!);
const scratch = join(import.meta.dir, "🗑️generated");
const stage = join(scratch, "xb");
const leases = join(scratch, "xl");
const manifestPath = ".semio-artifact.json";
const manifest = JSON.parse(await readFile(join(source, manifestPath), "utf8")) as { version: 1; owner: string; files: string[] };
const files = new Map(manifest.files.map(name => [name, join(source, name)]));
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
await mkdir(scratch, { recursive: true });
try {
  const started = Date.now();
  await routing.withScriptProcessEnvelope(
    routing.createScriptProcessEnvelope({ version: 1, owner: "artifact:descriptor-proof", maximumElapsedMilliseconds: 0 }, {}, Date.now()),
    async original => {
      const control = routing.createIssuedResourceControlV1(original, "artifact:descriptor-proof", 180_000);
      await publication.stageArtifacts(stage, manifest.owner, files, { control, signal: control.signal, leaseDirectory: leases });
    },
  );
  const stagedManifest = JSON.parse(await readFile(join(stage, manifestPath), "utf8"));
  if (stagedManifest.owner !== manifest.owner || stagedManifest.files.length !== files.size) throw Error("descriptor bundle membership differs");
  const digests: Record<string, string> = {};
  for (const name of ["semio-plugin-describe", "compilation/receipt.json", "compilation/index.json"]) {
    digests[name] = sha256(await readFile(join(stage, name)));
    if (digests[name] !== sha256(await readFile(join(source, name)))) throw Error("descriptor artifact digest differs " + name);
  }
  console.log(JSON.stringify({ complete: true, files: files.size, seconds: (Date.now() - started) / 1000, digests }));
} finally {
  await rm(stage, { recursive: true, force: true });
}
