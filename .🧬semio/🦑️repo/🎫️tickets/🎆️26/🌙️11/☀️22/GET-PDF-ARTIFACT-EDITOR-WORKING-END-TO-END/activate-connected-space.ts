import { cp, mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { productFingerprint } from "./browser-fingerprint.ts";
import { acceptanceProductsRootV1 } from "./acceptance-cut.ts";
import { prepareConnectedPdfSelectionV1 } from "./activation-cut-selection.ts";
import { assertConnectedVendorUnchangedV1, selectConnectedVendorV1, verifyConnectedVendorV1 } from "./activation-vendor.ts";
import { validateReseedEvidence } from "./activation-reseed-check.mjs";
import { pdfTicketOutputV1 } from "./connected-output.ts";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { receiveScriptProcessInvocation } from "@semio-tech/process/routing";

/** 🧭️ Stages the real hosted Space and PDF dependency closure in a private prototype. */
await receiveScriptProcessInvocation(process.env, async invocation => {
  const { repositoryRoot: original, codeRoot: root } = readNativeCallerAuthorityV1(invocation.capabilities);
  const generated = await pdfTicketOutputV1(invocation, import.meta.dir);
  const spaceOnly = process.argv[2] === "--space-only";
  if (process.argv.length > 3 || (process.argv[2] && !spaceOnly)) throw new Error("Expected no argument or --space-only");
  const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
  const plugin = join(os, "🔌️plugin");
  const dev = join(os, "🧑‍💻dev/♻️activation");
  const bundles = join(plugin, "🌐️browser-bundle");
  const materialization = join(bundles, "🏗️materialization");
  const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(join(materialization, "🟦️.ts"));
  const { pluginComponentBridgeSource } = await import(join(materialization, "🌉️component-bridge-source/🟦️.ts"));
  const { hostShimSource } = await import(join(materialization, "🪢️host-shim-source/🟦️.ts"));
  const { shardWorkerSource } = await import(join(materialization, "🧵️shard-worker-source/🟦️.ts"));
  const { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } = await import(join(materialization, "🧾️contract/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundles, "🕸️imports/🟦️.ts"));
  const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(join(bundles, "🛂️descriptor/🟦️.ts"));
  const { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY, moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { closeProjectedPluginV1, readGeneratedCatalogProjection, registryModuleDirectories } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
  const { renderPlaygroundSessionTypeScript } = await import(join(plugin, "📇️registry/🎮️playground/🧭️session/🟦️.ts"));
  const { nextActivationReceipt, publishActivationReceipt, playgroundSessionStagedOutputPath } = await import(join(dev, "🟦️.ts"));
  const { activationComponentDigestV1, activationFilesDigest } = await import(join(dev, "🔖️identity/🟦️.ts"));
  const { artifactFiles, fileDigest } = await import(join(bundles, "📦️distribution/📋️inventory/🟦️.ts"));
  const { exactSpaceCreateArtifactArgs } = await import(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🏗️staging/🟦️.ts"));
  const catalog = readGeneratedCatalogProjection(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"));
  const variant = catalog.playgrounds.find((row: { variant: string }) => row.variant === "s");
  if (variant?.pluginId !== "space" || !catalog.entries.some((row: { pluginId: string; host?: unknown }) => row.pluginId === "space" && row.host)) {
    throw new Error("The authored s playground does not identify the hosted Space program");
  }
  const directories = registryModuleDirectories(catalog.entries);
  const pdfClosure = spaceOnly ? [] : closeProjectedPluginV1("stdio-pdf", catalog.entries, undefined);
  if (!spaceOnly && (!pdfClosure.includes("stdio") || !pdfClosure.includes("stdio-pdf"))) {
    throw new Error("The hosted PDF declaration must resolve its Stdio dependency");
  }
  const closure = new Set(["space", ...pdfClosure]);
  const entries = catalog.entries.filter((row: { pluginId: string }) => closure.has(row.pluginId));
  const pdfDirectory = moduleDirectoryName("stdio-pdf", directories);
  const custody = process.env.PDF_CONNECTED_COMPONENT_CUSTODY;
  const custodyHashes = new Map<string, string>();
  if (custody) {
    const receipt = JSON.parse(await readFile(join(custody, "receipt.json"), "utf8")) as {
      version: number; state: string; cargoFinished: string; files: { name: string; sha256: string }[];
    };
    if (receipt.version !== 1 || receipt.state !== "complete" || receipt.cargoFinished !== "prototype" ||
        ![2, 6].includes(receipt.files.length) || new Set(receipt.files.map(file => file.name)).size !== receipt.files.length) {
      throw new Error("Connected activation requires the complete native component receipt");
    }
    for (const file of receipt.files) custodyHashes.set(file.name, file.sha256);
    for (const name of ["semio_hub_space_component.wasm", "semio_hub_stdio_component.wasm"]) {
      if (!/^[a-f0-9]{64}$/u.test(custodyHashes.get(name) ?? "")) throw new Error("Missing connected component digest " + name);
    }
  }
  const products = acceptanceProductsRootV1(original);
  const shared = join(products, "browser/prototype/modules");
  if (spaceOnly && (process.env.PDF_CONNECTED_COMPONENT_MODULE !== undefined || process.env.PDF_CONNECTED_SOURCE_ROOT !== undefined)) throw new Error("Space-only activation cannot select a PDF cut");
  const pdfSelection = spaceOnly ? undefined : await prepareConnectedPdfSelectionV1(products, process.env, pdfDirectory, original);
  const pdfSource = pdfSelection?.module ?? join(shared, pdfDirectory);
  const vendorSource = selectConnectedVendorV1(products, pdfSelection?.cut, PREVIEW2_VENDOR_RELATIVE);
  const vendorProof = pdfSelection?.cut ? await verifyConnectedVendorV1(products, vendorSource) : undefined;
  const proofPath = process.env.PDF_CONNECTED_COMPONENT_PROOF;
  if (!spaceOnly) {
    if (custody && !proofPath) throw new Error("Connected activation requires the verified PDF browser component receipt");
    if (proofPath) {
      const proof = JSON.parse(await readFile(proofPath, "utf8"));
      if (!isDeepStrictEqual(proof.files, await productFingerprint(pdfSource))) throw new Error("Connected activation PDF differs from the verified browser component receipt");
    }
  }
  const reseedActivation = process.env.PDF_CONNECTED_RESEED_ACTIVATION_ROOT;
  const reusedActivation = process.env.PDF_CONNECTED_REUSE_ACTIVATION_ROOT;
  if (reseedActivation && reusedActivation) throw new Error("Choose full activation reuse or fresh activation reseed");
  if (reusedActivation) {
    if (spaceOnly || !custody || !proofPath || dirname(reusedActivation) !== generated)
      throw new Error("Connected activation reuse requires a private root, complete component custody and the PDF proof");
    const evidence = JSON.parse(await readFile(join(reusedActivation, "evidence.json"), "utf8")) as {
      compiled: { pluginId: string; componentSha256: string }[];
      activated: { pluginId: string; artifactSha256: string }[];
    };
    const compiled = new Map(evidence.compiled.map(row => [row.pluginId, row.componentSha256]));
    const activated = new Map(evidence.activated.map(row => [row.pluginId, row.artifactSha256]));
    if (compiled.size !== 2 || evidence.compiled.length !== 2 || activated.size !== 3 || evidence.activated.length !== 3)
      throw new Error("Reused activation has the wrong artifact roster");
    for (const pluginId of ["space", "stdio"] as const) {
      const componentName = "semio_hub_" + pluginId + "_component.wasm";
      if (compiled.get(pluginId) !== custodyHashes.get(componentName))
        throw new Error("Reused activation has different component custody for " + pluginId);
    }
    for (const pluginId of ["space", "stdio", "stdio-pdf"] as const) {
      const module = join(reusedActivation, "modules", moduleDirectoryName(pluginId, directories));
      if (await activationComponentDigestV1(module) !== activated.get(pluginId))
        throw new Error("Reused activation has different installed files for " + pluginId);
    }
    const proof = JSON.parse(await readFile(proofPath, "utf8"));
    if (!isDeepStrictEqual(proof.files, await productFingerprint(join(reusedActivation, "modules", pdfDirectory))))
      throw new Error("Reused activation PDF differs from the verified browser component receipt");
    await pdfSelection?.recheck();
    if (vendorProof) await assertConnectedVendorUnchangedV1(products, vendorSource, join(reusedActivation, "modules", PREVIEW2_VENDOR_RELATIVE), vendorProof);
    console.log("Verified reusable Space, Stdio and PDF activation in " + reusedActivation);
    return;
  }

  let reseed: { compiled: ReturnType<typeof validateReseedEvidence>; modules: Map<string, string>; vendor: string; vendorDigest: string; evidenceBytes: Buffer } | undefined;
  if (reseedActivation) {
    if (spaceOnly || !custody || !proofPath || dirname(reseedActivation) !== generated) throw new Error("Connected activation reseed requires a private root, complete component custody and the PDF proof");
    const evidenceBytes = await readFile(join(reseedActivation, "evidence.json"));
    const evidence = JSON.parse(evidenceBytes.toString("utf8"));
    const modules = new Map<string, string>(), installed: Record<string, string> = {}, raw: Record<string, string> = {};
    for (const id of ["space", "stdio", "stdio-pdf"]) {
      const path = join(reseedActivation, "modules", moduleDirectoryName(id, directories));
      modules.set(id, path); installed[id] = await activationComponentDigestV1(path);
    }
    for (const id of ["space", "stdio"]) {
      const name = `semio_hub_${id}_component.wasm`;
      raw[id] = await fileDigest(join(custody, name));
      if (raw[id] !== custodyHashes.get(name)) throw new Error("Reseed raw component differs from custody for " + id);
      const entry = entries.find((row: { pluginId: string }) => row.pluginId === id);
      if (!entry || entry.wasmOut !== name) throw new Error("Reseed catalog component identity differs for " + id);
      const module = modules.get(id)!;
      if (await readFile(join(module, PLUGIN_HOST_SHIM_FILE), "utf8") !== hostShimSource() || await readFile(join(module, MODULE_BRIDGE_FILE), "utf8") !== pluginComponentBridgeSource(name.replace(/\.wasm$/u, ""))) throw new Error("Reseed runtime shim differs for " + id);
    }
    const compiled = validateReseedEvidence(evidence, raw, installed);
    const priorWorker = join(reseedActivation, "modules", MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE);
    if (await readFile(priorWorker, "utf8") !== shardWorkerSource()) throw new Error("Reseed worker runtime differs");
    const vendor = join(reseedActivation, "modules", PREVIEW2_VENDOR_RELATIVE);
    const vendorDigest = await activationFilesDigest(artifactFiles(vendor));
    if (vendorDigest !== await activationFilesDigest(artifactFiles(vendorSource))) throw new Error("Reseed vendor runtime differs");
    for (const row of compiled) if (createHash("sha256").update(await readFile(join(modules.get(row.pluginId)!, "🛂️.descriptor.semio"))).digest("hex") !== row.descriptorSha256) throw new Error("Reseed descriptor differs for " + row.pluginId);
    reseed = { compiled, modules, vendor, vendorDigest, evidenceBytes };
  }

  const candidate = await mkdtemp(join(generated, "s-local-"));
  const modules = join(candidate, "modules");
  const activation = join(candidate, "activation");
  const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
  await mkdir(modules, { recursive: true });
  await mkdir(join(candidate, "extensions"));
  await mkdir(dirname(vendor), { recursive: true });
  await cp(reseed?.vendor ?? vendorSource, vendor, { recursive: true });
  if (vendorProof) await assertConnectedVendorUnchangedV1(products, vendorSource, vendor, vendorProof);
  if (reseed && (await activationFilesDigest(artifactFiles(vendor)) !== reseed.vendorDigest || await activationFilesDigest(artifactFiles(reseed.vendor)) !== reseed.vendorDigest || await activationFilesDigest(artifactFiles(vendorSource)) !== reseed.vendorDigest)) throw new Error("Reseed vendor runtime changed during copy");
  const installed = [];
  if (!spaceOnly) {
    const pdf = join(modules, pdfDirectory);
    const digest = await activationComponentDigestV1(pdfSource);
    await cp(pdfSource, pdf, { recursive: true });
    if (await activationComponentDigestV1(pdf) !== digest) throw new Error("The installed PDF module changed during the isolated copy");
    await pdfSelection?.recheck();
    if (proofPath && !isDeepStrictEqual(JSON.parse(await readFile(proofPath, "utf8")).files, await productFingerprint(pdf))) throw new Error("The installed PDF module differs from its proof");
    installed.push({ pluginId: "stdio-pdf", artifactSha256: digest });
  }
  await mkdir(join(modules, MODULE_SHARD_DIRECTORY), { recursive: true });
  await writeFile(join(modules, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), shardWorkerSource());
  const staged = [];
  for (const entry of entries.filter((row: { pluginId: string }) => row.pluginId !== "stdio-pdf")) {
    const { pluginId, wasmOut } = entry;
    if (reseed) {
      const prior = reseed.compiled.find(row => row.pluginId === pluginId);
      if (!prior) throw new Error("Reseed module is outside the verified roster: " + pluginId);
      const source = reseed.modules.get(pluginId)!, output = join(modules, moduleDirectoryName(pluginId, directories));
      if (await activationComponentDigestV1(source) !== prior.artifactSha256) throw new Error("Reseed module changed before copy: " + pluginId);
      await cp(source, output, { recursive: true });
      if (await activationComponentDigestV1(output) !== prior.artifactSha256 || await activationComponentDigestV1(source) !== prior.artifactSha256) throw new Error("Reseed module changed during copy: " + pluginId);
      staged.push(prior);
      continue;
    }
    const wasmRoot = custody ?? (await readFile(join(generated, `connected-${pluginId}-wasm-dir.txt`), "utf8")).trim();
    const wasm = join(wasmRoot, wasmOut);
    const base = wasmOut.replace(/\.wasm$/u, "");
    const output = join(modules, moduleDirectoryName(pluginId, directories));
    const stripped = join(candidate, `${pluginId}.wasm`);
    const strip = Bun.spawnSync(["node", join(import.meta.dir, "strip-component-names.mjs"), wasm, stripped], { stdout: "inherit", stderr: "inherit" });
    if (strip.exitCode !== 0) throw new Error(`The compiled ${pluginId} component could not be staged`);
    await mkdir(output, { recursive: true });
    await writeFile(join(output, PLUGIN_HOST_SHIM_FILE), hostShimSource());
    await transpilePluginComponentModulesAsync(stripped, output, base, { repoRoot: root, mode: "prototype", environment: process.env, preview2VendorDir: vendor });
    rewritePreview2ShimImports(join(output, `${base}.js`), vendor);
    const probe = Bun.spawnSync(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(output, `${base}.js`)], { cwd: root, stdout: "pipe", stderr: "inherit", maxBuffer: 16 * 1024 * 1024 });
    if (probe.exitCode !== 0) throw new Error(`The compiled ${pluginId} browser component did not describe itself`);
    const description = finalizePluginDescriptor(Buffer.from(probe.stdout.toString().trim(), "base64"), pluginId);
    if (pluginId === "space" && !exactSpaceCreateArtifactArgs(JSON.parse(description.json))) {
      throw new Error("The Space browser component must own the declared artifact creation action");
    }
    await writeFile(join(output, "🛂️.descriptor.semio"), description.pack);
    await writeFile(join(output, "🔣️.json"), description.json);
    await writeFile(join(output, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base));
    const component = createHash("sha256");
    for await (const chunk of createReadStream(wasm)) component.update(chunk);
    const componentSha256 = component.digest("hex");
    if (custody && componentSha256 !== custodyHashes.get(wasmOut)) {
      throw new Error("Connected component changed during staging " + wasmOut);
    }
    staged.push({
      pluginId, artifactSha256: await activationComponentDigestV1(output),
      componentSha256,
      descriptorSha256: createHash("sha256").update(description.pack).digest("hex"),
    });
  }
  if (reseed && proofPath && custody && reseedActivation) {
    if (!(await readFile(join(reseedActivation, "evidence.json"))).equals(reseed.evidenceBytes)) throw new Error("Reseed evidence changed during activation");
    for (const row of reseed.compiled) if (await fileDigest(join(custody, `semio_hub_${row.pluginId}_component.wasm`)) !== row.componentSha256) throw new Error("Reseed raw component changed during activation: " + row.pluginId);
    const proof = JSON.parse(await readFile(proofPath, "utf8"));
    if (!isDeepStrictEqual(proof.files, await productFingerprint(pdfSource)) || !isDeepStrictEqual(proof.files, await productFingerprint(join(modules, pdfDirectory)))) throw new Error("Reseed PDF changed during activation");
  }
  const artifacts = [...staged.map(({ pluginId, artifactSha256 }) => ({ pluginId, artifactSha256 })), ...installed];
  publishActivationReceipt(activation, nextActivationReceipt("s", "prototype", artifacts));
  const session = playgroundSessionStagedOutputPath(join(candidate, "sessions"), "s");
  await mkdir(dirname(session), { recursive: true });
  await writeFile(session, renderPlaygroundSessionTypeScript("s", { ...catalog, entries }));
  await writeFile(join(candidate, "evidence.json"), JSON.stringify({ compiled: staged, activated: artifacts }, null, 2));
  await pdfSelection?.recheck();
  if (vendorProof) await assertConnectedVendorUnchangedV1(products, vendorSource, vendor, vendorProof);
  if (!spaceOnly && proofPath && !isDeepStrictEqual(JSON.parse(await readFile(proofPath, "utf8")).files, await productFingerprint(join(modules, pdfDirectory)))) throw new Error("The activated PDF module changed before publication");
  await writeFile(join(generated, spaceOnly ? "connected-space-only-activation-root" : "connected-activation-root"), candidate);
  console.log(`Activated s prototype with ${artifacts.map(row => row.pluginId).join(", ")} in ${candidate}`);
});
