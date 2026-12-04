import { randomUUID } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { privateCadReceiptNamesMatchV1 } from "./cad-private-receipt-contract.ts";
import { fileSha256V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { discoverPluginBuildTargets } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { developmentRuntimeRoot, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { browserProductRootsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts";
import { activationComponentDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { serveInstanceLayoutV1, serveInstanceDataDirectoryV1, serveInstanceEnvironmentV1, serveInstanceRootsV1, seedServeInstanceV1, stageServeInstanceComponentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";

/** 🧊️ Seeds an isolated instance and installs only the verified corrected CAD component. */
const root = process.cwd(), ticket = import.meta.dir, generated = join(ticket, "🗑️generated"), args = process.argv.slice(2);
if (args.length !== 0 && (args.length !== 2 || args[0] !== "--receipt" || !isAbsolute(args[1]!))) throw Error("Provide an absolute labeled private receipt");
const receiptPath = args.length === 0 ? join(generated, "cad-obj-frozen-component-receipt.json") : resolve(args[1]!);
if (dirname(receiptPath) !== generated || (args.length !== 0 && !/^cad-fresh-[a-z0-9-]+-receipt\.json$/u.test(basename(receiptPath)))) throw Error("Private receipt must be an explicitly labeled ticket receipt");
if (args.length !== 0 && !lstatSync(receiptPath).isFile()) throw Error("Fresh private receipt must be a regular file");
const input = JSON.parse(readFileSync(receiptPath, "utf8")) as { snapshot?: string; component?: string; sha256?: string; size?: number; trackedSources?: Record<string, string>; sourceWitness?: { file: string; sha256: string } };
if (!/^sha256:[a-f0-9]+$/u.test(input.snapshot ?? "") || !/^[a-f0-9]{64}$/u.test(input.sha256 ?? "") || !input.component || !Number.isSafeInteger(input.size) || !input.trackedSources || Object.keys(input.trackedSources).length !== 2) throw Error("Successful frozen CAD component receipt required");
const component = resolve(input.component), digest = input.sha256!;
const verify = async () => {
  if (statSync(component).size !== input.size || await fileSha256V1(component) !== digest) throw Error("Frozen CAD component changed");
  if (input.sourceWitness !== undefined) {
    const { file, sha256 } = input.sourceWitness;
    if (!privateCadReceiptNamesMatchV1(basename(receiptPath), file) || !/^[a-f0-9]{64}$/u.test(sha256)) throw Error("Frozen component witness reference required");
    const witness = join(generated, file);
    if ((args.length !== 0 && !lstatSync(witness).isFile()) || statSync(witness).size > 8192 || await fileSha256V1(witness) !== sha256) throw Error("Frozen component witness changed");
    const recorded = JSON.parse(readFileSync(witness, "utf8")) as { snapshot?: string; fullSnapshot?: string; leaseOwner?: number; snapshotReceiptSha256?: string; trackedSources?: Record<string, string> };
    if (recorded.snapshot !== input.snapshot || !/^sha256:[a-f0-9]{64}$/u.test(recorded.fullSnapshot ?? "") || !recorded.fullSnapshot!.startsWith(input.snapshot!) || !Number.isSafeInteger(recorded.leaseOwner) || !/^[a-f0-9]{64}$/u.test(recorded.snapshotReceiptSha256 ?? "") || Object.keys(recorded.trackedSources ?? {}).length !== 2) throw Error("Frozen component witness does not bind the snapshot");
    for (const [path, sha] of Object.entries(input.trackedSources!)) {
      if (!/^[a-f0-9]{64}$/u.test(sha) || recorded.trackedSources?.[path] !== sha) throw Error("Frozen component witness does not bind the corrective sources");
    }
  } else {
    if (args.length !== 0) throw Error("Fresh private receipt requires its captured source witness");
    for (const [path, sha] of Object.entries(input.trackedSources!)) {
      const source = resolve(root, path);
      if (relative(root, source).startsWith("..") || isAbsolute(relative(root, source)) || !/^[a-f0-9]{64}$/u.test(sha) || await fileSha256V1(source) !== sha) throw Error("Frozen component source changed");
    }
  }
};
await verify();
const owner = "cad-obj-" + randomUUID(), layout = serveInstanceLayoutV1(root, owner, "cad", "prototype"), environment = { ...serveInstanceEnvironmentV1(layout), S_DATA_DIR: serveInstanceDataDirectoryV1(join(root, ".cache/b/p/m"), layout), SEMIO_VITE_CACHE_DIRECTORY: join(root, ".cache/b/p/m/v", layout.ownerKey) };
const actual = serveInstanceRootsV1(root, "prototype", environment);
if (!actual || actual.moduleRoot !== layout.modules || actual.activationRoot !== layout.activation || actual.extensionsRoot !== layout.extensions) throw Error("Private serve instance roots disagree");
const shared = browserProductRootsV1(root, "prototype").modules, runtime = developmentRuntimeRoot(root, "cad", "prototype", "react"), activation = readActivationReceipt(join(runtime, "activation"));
const targets = discoverPluginBuildTargets(root), names = new Map(targets.map(row => [row.pluginId, row.directoryName]));
const roster = { ...activation, plugins: activation.plugins.filter(row => row.pluginId !== "cad") }, receiptIdentity = JSON.stringify(activation), observed = new Map<string, string>();
for (const row of roster.plugins) {
  const name = names.get(row.pluginId);
  if (!name) throw Error("Unknown activated plugin " + row.pluginId);
  observed.set(row.pluginId, await activationComponentDigestV1(join(shared, name)));
}
if (JSON.stringify(readActivationReceipt(join(runtime, "activation"))) !== receiptIdentity) throw Error("Shared activation changed before private seed");
mkdirSync(layout.modules, { recursive: true });
const seeded = await seedServeInstanceV1(layout, { sourceModuleRoot: shared, sourceExtensionsRoot: join(runtime, "extensions"), sourceReceipt: roster, directoryName: id => { const name = names.get(id); if (!name) throw Error("Unknown activated plugin " + id); return name; } });
if (JSON.stringify(readActivationReceipt(join(runtime, "activation"))) !== receiptIdentity) throw Error("Shared activation changed during private seed");
for (const row of seeded) {
  const name = names.get(row.pluginId)!;
  if (observed.get(row.pluginId) !== row.artifactSha256 || observed.get(row.pluginId) !== await activationComponentDigestV1(join(shared, name))) throw Error("Activated module changed during private seed: " + row.pluginId);
}
const name = names.get("cad");
if (!name) throw Error("CAD plugin directory missing");
const stageRoot = join(generated, "private-" + layout.ownerKey);
mkdirSync(stageRoot, { recursive: false });
const child = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "native-stage-modules.ts"), "cad"], { cwd: root, env: { ...process.env, CAD_NATIVE_STAGE_PRIVATE_ROOT: stageRoot, CAD_NATIVE_STAGE_CAD_WASM: component }, stdio: "inherit" });
if (child.status !== 0) throw Error("Private CAD materialization failed");
const descriptorCheck = spawnSync("repo", [
  "tools", "exec", "--light", "python", "--", join(ticket, "check-staged-descriptors.py"),
  "--modules", join(stageRoot, "modules"), "--plugin", name,
], { cwd: root, stdio: "inherit", timeout: 30_000 });
const descriptorComparison = descriptorCheck.status === 0 ? "matched" : "unverified";
console.log("Private CAD descriptor comparison", descriptorComparison, digest,
  descriptorCheck.error?.message ?? descriptorCheck.status ?? descriptorCheck.signal);
await verify();
await stageServeInstanceComponentV1(layout, { sourceModuleRoot: join(stageRoot, "modules"), pluginId: "cad", directoryName: name });
const output = join(stageRoot, "instance.json"), transpiled = join(stageRoot, "work", name, "transpiled");
writeFileSync(output, JSON.stringify({ version: 1, digest, snapshot: input.snapshot, descriptorComparison, environment, instanceRoot: layout.root, transpiled }, null, 2) + "\n", { flag: "wx" });
console.log("Prepared private CAD instance", output);
