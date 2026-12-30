import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import openingCases from "./wgpu-store-opening.cases.json";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_SCHEMA_ID, COMPONENT_TARGET, componentReceiptValueV1, encodeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { renderFrameWorker } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { createExtensionStore, readExtensionStoreGroups, EXTENSION_PACKAGE_DIRECTORY, EXTENSION_STATIC_ROUTE, packExtensionPackage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";

const bundleRoot = fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript", import.meta.url));
const { content } = await renderFrameWorker(bundleRoot);
const hostBundle = await Bun.build({entrypoints:[import.meta.dir+"/wgpu-group-host-entry.ts"],target:"browser",format:"esm",define:{"import.meta.vitest":"false"}});
if (!hostBundle.success) throw new AggregateError(hostBundle.logs,"host fixture bundling failed");
const hostCode = await hostBundle.outputs[0]!.text();
const header = { "Content-Type": "text/javascript", "Cache-Control": "no-store" };
const fixtureId = "fixture-extension";
const versions = ["1.0.0", "2.0.0", "3.0.0"];
const fixtureDigest = "d".repeat(64);
const branchComponentHash = createHash("sha256").update(extensionPackageFixtureV1().componentWasm).digest("hex");
const hits: string[] = [];
const installRoot = mkdtempSync(join(import.meta.dirname, "🗑️generated", "bw-"));
const store = createExtensionStore({ installRoot, repoRoot: installRoot, materializer: async input => {
  writeFileSync(join(input.outDir, "bridge.js"), "export {};");
  return { moduleUrl: input.moduleDirectoryUrl + "/bridge.js" };
} });
const probe = `
import "/frame.js";
const record = (version, fileVersion = version) => JSON.stringify({
  extensionId: "fixture-extension", directoryName: "🧩️extension", version,
  label: { native: { en: "Fixture extension", de: "Fixture-Erweiterung" }, reuse: { en: "Fixture extension", de: "Fixture-Erweiterung" } },
  extends: "fixture-host", moduleUrl: "/fixture/" + fileVersion + "/plugin.mjs", packageHash: version[0].repeat(64), installedAt: 1,
});
const stockSeen = Promise.withResolvers();
const externalDone = Promise.withResolvers();
const groupChangeDone = Promise.withResolvers();
addEventListener("message", event => { if (event.data?.kind === "fixture-original-seen") stockSeen.resolve(event.data.command); if (event.data?.kind === "fixture-external-complete") externalDone.resolve(); if (event.data?.kind === "fixture-group-changed") groupChangeDone.resolve(); });
const message = async run => { try { await run(); return null; } catch (error) { return error.message; } };
const install = (version, served) => globalThis.semioWgpuInstallExtension(record(version, served));
const retire = () => globalThis.semioWgpuRetireExtension("fixture-extension");
try {
  const first = await install("1.0.0");
  const staged = await message(() => first.handle.createApp("unused"));
  const firstVersion = JSON.parse(first.handle.manifest()).version;
  first.commit();
  const invalid = await message(() => install("2.0.0", "1.0.0"));
  const firstAfterRefusal = await message(() => first.handle.readAppDocumentIdentity(-1));
  const cancelled = await install("2.0.0");
  await cancelled.cancel();
  const cancelledCommit = await message(() => cancelled.commit());
  const firstAfterCancellation = await message(() => first.handle.readAppDocumentIdentity(-1));
  const replacement = await install("2.0.0");
  const replacementVersion = JSON.parse(replacement.handle.manifest()).version;
  replacement.commit();
  const oldAfterSwap = await message(() => first.handle.createApp("unused"));
  const racing = await install("3.0.0");
  await retire();
  const racingCommit = await message(() => racing.commit());
  const replacementAfterRetire = await message(() => replacement.handle.createApp("unused"));
  const ids = ["fixture-extension"];
  const roster = row => globalThis.semioWgpuSyncExtensionRecords(JSON.stringify(row));
  const publishedRoster = async version => {
    const response = await fetch("/fixture-store" + (version ? "/" + version : ""));
    if (!response.ok) throw new Error(await response.text());
    return response.json();
  };
  const prepareGroup = operation => globalThis.semioWgpuPreparePluginReload(operation, JSON.stringify(ids), JSON.stringify(["space"]));
  const previousRoster = await publishedRoster("2.0.0");
  roster(previousRoster);
  const changed = await prepareGroup("changed-store");
  const currentRoster = await publishedRoster("3.0.0");
  roster(currentRoster);
  const staleGroup = await message(() => changed.commit(ids));
  const discardedSnapshot = !roster(previousRoster);
  const conflictingRevision = await message(() => roster({...previousRoster, revision: currentRoster.revision}));
  const unchecked = await prepareGroup("unchecked-store");
  const uncheckedGroup = await message(() => unchecked.commit(ids));
  const group = await prepareGroup("load-store");
  const groupSource = group.sources[0];
  const groupVersion = JSON.parse(group.bridges[0].manifest()).version;
  roster(await publishedRoster());
  group.commit(ids);
  const idleStoreOwners = JSON.parse(globalThis.semioWgpuActiveStoreOwners());
  const retireGroup = JSON.parse(await globalThis.semioWgpuRetirePluginGroup(JSON.stringify(ids)));
  const retiredGroupHandle = await message(() => group.bridges[0].createApp("unused"));
  roster(await publishedRoster());
  const suppressed = globalThis.semioWgpuPluginSuppressed(ids[0]);
  const restore = await prepareGroup("restore-store");
  roster(await publishedRoster());
  restore.commit(ids);
  const restored = !globalThis.semioWgpuPluginSuppressed(ids[0]);
  const opening = restore.bridges[0].createApp("fixture-app");
  void opening.catch(() => {});
  const openingOwners = JSON.parse(globalThis.semioWgpuActiveStoreOwners());
  const originalCommand = await Promise.race([stockSeen.promise, new Promise((_, reject) => setTimeout(() => reject(new Error("original stock request was not observed")), 4000))]);
  const openingUnload = await message(() => globalThis.semioWgpuRetirePluginGroup(JSON.stringify(ids)));
  const openingCandidate = await prepareGroup("opening-store");
  roster(await publishedRoster());
  const openingSwap = await message(() => openingCandidate.commit(ids));
  const openingDelta = await globalThis.semioWgpuPrepareStoreDelta("opening-delta", JSON.stringify(ids), JSON.stringify(["space", ...ids]), "[]");
  roster(await publishedRoster());
  const openingDeltaSwap = await message(() => openingDelta.commit(ids, []));
  const retainedOpeningOwner = JSON.parse(globalThis.semioWgpuActiveStoreOwners());
  postMessage({ kind: "fixture-stock-release" });
  const openingFailure = await Promise.race([opening.then(() => "unexpected-success", error => String(error)), new Promise((_, reject) => setTimeout(() => reject(new Error("opening did not settle")), 4000))]);
  const settledOwners = JSON.parse(globalThis.semioWgpuActiveStoreOwners());
  const settledRetirement = JSON.parse(await globalThis.semioWgpuRetirePluginGroup(JSON.stringify(ids)));
  const deltaRestore = await prepareGroup("delta-restore");
  roster(await publishedRoster());
  deltaRestore.commit(ids);
  const withdrawnRoster = await (await fetch("/fixture-withdraw")).json();
  roster(withdrawnRoster);
  const delta = () => globalThis.semioWgpuPrepareStoreDelta("automatic-delta", "[]", JSON.stringify(["space", ...ids]), JSON.stringify(ids));
  const uncheckedDelta = await delta();
  const unverifiedWithdrawal = await message(() => uncheckedDelta.commit([], ids));
  const withdrawal = await delta();
  roster(await publishedRoster());
  withdrawal.commit([], ids);
  const withdrawnOwner = await message(() => deltaRestore.bridges[0].createApp("unused"));
  const withdrawalSuppressed = globalThis.semioWgpuPluginSuppressed(ids[0]);
  const pairIds = ["fixture-extension", "fixture-extension-other"];
  roster(await (await fetch("/fixture-pair/install")).json());
  const pair = await globalThis.semioWgpuPrepareStoreDelta("pair-load", JSON.stringify(pairIds), JSON.stringify(["space"]), "[]");
  roster(await publishedRoster());
  pair.commit(pairIds, []);
  const pairHandles = pair.bridges;
  roster(await (await fetch("/fixture-pair/mixed")).json());
  const mixed = await globalThis.semioWgpuPrepareStoreDelta("pair-mixed", JSON.stringify([pairIds[0]]), JSON.stringify(["space", ...pairIds]), JSON.stringify([pairIds[1]]));
  const mixedVersion = JSON.parse(mixed.bridges[0].manifest()).version;
  roster(await publishedRoster());
  mixed.commit([pairIds[0]], [pairIds[1]]);
  const mixedOldFirst = await message(() => pairHandles[0].createApp("unused"));
  const mixedOldSecond = await message(() => pairHandles[1].createApp("unused"));
  const mixedSuppression = pairIds.map(id => globalThis.semioWgpuPluginSuppressed(id));
  const otherOperation = await prepareGroup("extension-store-refresh");
  const unrelatedCancellation = globalThis.semioWgpuCancelStoreDelta("extension-store-refresh");
  otherOperation.cancel();
  await fetch("/fixture-hold");
  const slow = globalThis.semioWgpuPrepareStoreDelta("slow-auto", JSON.stringify([pairIds[0]]), JSON.stringify(["space", pairIds[0]]), "[]");
  void slow.catch(() => {});
  await fetch("/fixture-wait");
  const responsive = await new Promise(resolve => setTimeout(() => resolve(true), 0));
  const cancelledSlow = globalThis.semioWgpuCancelStoreDelta("slow-auto");
  const priorityManual = await prepareGroup("manual-priority");
  const manualPreempted = priorityManual.sources[0] === "store";
  priorityManual.cancel();
  await fetch("/fixture-release");
  const slowRejected = await slow.then(() => false, () => true);
  const retryAfterCancel = await globalThis.semioWgpuPrepareStoreDelta("after-slow", JSON.stringify([pairIds[0]]), JSON.stringify(["space", pairIds[0]]), "[]");
  retryAfterCancel.cancel();
  await fetch("/fixture-hold");
  const slowManual = prepareGroup("slow-manual");
  void slowManual.catch(() => {});
  await fetch("/fixture-wait");
  const manualCancelled = globalThis.semioWgpuCancelPluginReload("slow-manual");
  const nextManual = await prepareGroup("next-manual");
  const manualRetryReady = nextManual.sources[0] === "store";
  nextManual.cancel();
  await fetch("/fixture-release");
  const manualRejected = await slowManual.then(() => false, () => true);
  const staleDelta = await globalThis.semioWgpuPrepareStoreDelta("cross-tab", JSON.stringify([pairIds[0]]), JSON.stringify(["space", pairIds[0]]), "[]");
  const staleCandidateVersion = JSON.parse(staleDelta.bridges[0].manifest()).version;
  const authorizedRoster = await publishedRoster();
  roster(authorizedRoster);
  postMessage({ kind: "fixture-external-mutate" });
  await externalDone.promise;
  staleDelta.commit([pairIds[0]], []);
  const durable = await publishedRoster();
  const durableAfterExternal = durable.extensions.find(row => row.extensionId === pairIds[0]).version;
  const oldRecord = authorizedRoster.extensions.find(row => row.extensionId === pairIds[0]);
  const oldDescriptor = await (await fetch(new URL("🔣️.json", new URL(oldRecord.moduleUrl, self.location.href)))).json();
  const retainedGenerationVersion = oldDescriptor.manifest.version;
  const oldSnapshotCommitted = staleCandidateVersion !== durableAfterExternal;
  const rosterAdvanced = durable.storeId === authorizedRoster.storeId && durable.revision > authorizedRoster.revision;
  roster(durable);
  const converge = await globalThis.semioWgpuPrepareStoreDelta("cross-tab-converge", JSON.stringify([pairIds[0]]), JSON.stringify(["space", pairIds[0]]), "[]");
  const convergedVersion = JSON.parse(converge.bridges[0].manifest()).version;
  roster(await publishedRoster());
  converge.commit([pairIds[0]], []);
  const staleBridgeAfterConvergence = await message(() => staleDelta.bridges[0].createApp("unused"));
  roster(await (await fetch("/fixture-branches")).json());
  const prerequisite = "branch-prerequisite", branchA = "branch-a", branchB = "branch-b";
  const stage = (operation, selected) => globalThis.semioWgpuPreparePluginReload(operation, JSON.stringify(selected), JSON.stringify(["space", pairIds[0]]));
  const seed = await stage("branch-seed", [prerequisite]);
  roster(await publishedRoster()); seed.commit([prerequisite]);
  await globalThis.semioWgpuRetirePluginGroup(JSON.stringify([prerequisite]));
  const blockedBranch = await message(() => stage("branch-both", [branchA, branchB]));
  const groups = JSON.parse(await globalThis.semioWgpuHostIo(JSON.stringify({op:"extension-store-groups"}), null));
  if(groups.error) throw Error(groups.error);
  roster(groups.roster);
  const groupIds = groups.groups.filter(row => row.tags.includes("watch-group")).map(row => row.extensionId).sort();
  const groupDependencies = groups.groups.find(row => row.extensionId === branchA).dependencies.map(row => row.pluginId);
  const groupOwnersMatch = groups.groups.every(row => groups.roster.extensions.some(record => record.extensionId === row.extensionId && record.packageHash === row.packageHash));
  await fetch("/fixture-optional-arm");
  const partial = await globalThis.semioWgpuPreparePluginGroup("branch-partial", JSON.stringify(groupIds), JSON.stringify(["space", pairIds[0]]));
  const partialFailures = partial.failures;
  const unsafePartial = await message(() => partial.commit([branchA]));
  postMessage({kind:"fixture-group-mutate"});
  await groupChangeDone.promise;
  const newerGroups = JSON.parse(await globalThis.semioWgpuHostIo(JSON.stringify({op:"extension-store-groups"}), null));
  if(newerGroups.error) throw Error(newerGroups.error);
  roster(newerGroups.roster);
  const staleProjectionGroup = await message(() => partial.commit([branchB]));
  const freshIds = newerGroups.groups.filter(row => row.tags.includes("watch-group")).map(row => row.extensionId).sort();
  await fetch("/fixture-optional-arm");
  const refreshed = await globalThis.semioWgpuPreparePluginGroup("branch-refreshed", JSON.stringify(freshIds), JSON.stringify(["space", pairIds[0]]));
  const finalGroups = JSON.parse(await globalThis.semioWgpuHostIo(JSON.stringify({op:"extension-store-groups"}), null));
  roster(finalGroups.roster); refreshed.commit([branchB]);
  const healthyBridge = refreshed.bridges[refreshed.ids.indexOf(branchB)];
  const healthyManifest = JSON.parse(healthyBridge.manifest());
  const healthyBranchVersion = healthyManifest.version;
  const projectedDependencies = healthyManifest.dependencies.map(row => row.pluginId);
  const healthyIdentity = JSON.parse(healthyBridge.packageIdentity());
  const healthyPackage = healthyIdentity.packageId;
  const healthyComponent = healthyIdentity.componentSha256;
  const prerequisiteStillSuppressed = globalThis.semioWgpuPluginSuppressed(prerequisite);
  await fetch("/fixture-corrupt-arm");
  const corrupt = await globalThis.semioWgpuPreparePluginGroup("branch-corrupt", JSON.stringify([branchA, branchB]), JSON.stringify(["space", pairIds[0], branchB]));
  const corruptFailures = corrupt.failures;
  roster(await publishedRoster()); corrupt.commit([branchB]);
  const beforeUnload = JSON.parse(await globalThis.semioWgpuHostIo(JSON.stringify({op:"extension-store-groups"}), null));
  const selectedBeforeUnload = beforeUnload.groups.filter(row => row.tags.includes("watch-group")).map(row => row.extensionId).sort();
  await fetch("/fixture-branch-added");
  const unloadSnapshot = JSON.parse(await globalThis.semioWgpuHostIo(JSON.stringify({op:"extension-store-groups"}), null));
  if (unloadSnapshot.error) throw Error(unloadSnapshot.error);
  roster(unloadSnapshot.roster);
  const freshUnloadMembers = unloadSnapshot.groups.filter(row => row.tags.includes("watch-group")).map(row => row.extensionId).sort();
  const dormantMembers = freshUnloadMembers.filter(id => id !== branchB);
  const mixedRetirement = JSON.parse(await globalThis.semioWgpuRetirePluginGroup(JSON.stringify([branchB]), undefined, JSON.stringify(dormantMembers)));
  const mixedRetirementOwner = await message(() => corrupt.bridges[corrupt.ids.indexOf(branchB)].createApp("unused"));
  const mixedRetirementSuppressed = freshUnloadMembers.map(id => globalThis.semioWgpuPluginSuppressed(id));
  const dormantActivation = await message(() => globalThis.semioWgpuInstallPlugin("branch-fresh", false));
  postMessage({ kind: "extension-proof-result", observation: { staged, firstVersion, invalid, firstAfterRefusal, cancelledCommit, firstAfterCancellation, replacementVersion, oldAfterSwap, racingCommit, replacementAfterRetire, staleGroup, discardedSnapshot, conflictingRevision, uncheckedGroup, groupSource, groupVersion, idleStoreOwners, retireGroup, retiredGroupHandle, suppressed, restored, openingOwners, originalCommand, openingUnload, openingSwap, openingDeltaSwap, retainedOpeningOwner, openingFailure, settledOwners, settledRetirement, unverifiedWithdrawal, withdrawnOwner, withdrawalSuppressed, mixedVersion, mixedOldFirst, mixedOldSecond, mixedSuppression, responsive, unrelatedCancellation, cancelledSlow, manualPreempted, slowRejected, manualCancelled, manualRetryReady, manualRejected, staleCandidateVersion, durableAfterExternal, retainedGenerationVersion, oldSnapshotCommitted, rosterAdvanced, convergedVersion, staleBridgeAfterConvergence, blockedBranch, groupIds, groupDependencies, groupOwnersMatch, staleProjectionGroup, partialFailures, unsafePartial, healthyBranchVersion, projectedDependencies, healthyPackage, healthyComponent, prerequisiteStillSuppressed, corruptFailures, selectedBeforeUnload, freshUnloadMembers, mixedRetirement, mixedRetirementOwner, mixedRetirementSuppressed, dormantActivation } });
} catch (error) { postMessage({ kind: "extension-proof-result", observation: { failure: error.stack || String(error) } }); }
`;
let optionalDescriptor = false;
let corruptDescriptor = false;
let heldDescriptor: { entered: ReturnType<typeof Promise.withResolvers<void>>; released: ReturnType<typeof Promise.withResolvers<void>>; claimed: boolean } | undefined;
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  if (path === "/frame.js") return new Response(content, { headers: header });
  if (path === "/host.js") return new Response(hostCode, { headers: header });
  if (path === EXTENSION_STATIC_ROUTE + "/install" && new URL(request.url).searchParams.get("groups") === "1") return Response.json(await readExtensionStoreGroups(store));
  if (path === "/probe.js") return new Response(probe, { headers: header });
  if (path === "/") return new Response("<!doctype html><meta charset=utf-8><title>Semio extension custody proof</title><link rel=icon href=data:,>", { headers: { "Content-Type": "text/html" } });
  if (path === "/fixture-optional-arm") { optionalDescriptor = true; return new Response("ok"); }
  if (path === "/fixture-corrupt-arm") { corruptDescriptor = true; return new Response("ok"); }
  if (path === "/fixture-hold") { heldDescriptor = { entered: Promise.withResolvers<void>(), released: Promise.withResolvers<void>(), claimed: false }; return new Response("ok"); }
  if (path === "/fixture-wait") { await heldDescriptor!.entered.promise; return new Response("ok"); }
  if (path === "/fixture-release") { heldDescriptor!.released.resolve(); return new Response("ok"); }
  if (path === "/fixture-store") return Response.json(await store.roster());
  if (path === "/fixture-branches") {
    for (const [extensionId,directoryName,dependencies] of [["branch-prerequisite","🧮️p",[{pluginId:"space",version:"=1.0.0"}]],["branch-a","🪴️a",[{pluginId:"space",version:"=1.0.0"},{pluginId:"branch-prerequisite",version:"=1.0.0"}]],["branch-b","🧭️b",[{pluginId:"space",version:"=1.0.0"}]]]) {
      const manifest={...extensionPackageFixtureV1().manifest,extensionId,directoryName,version:"1.0.0",dependencies};
      await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({manifest,tags:extensionId === "branch-a" || extensionId === "branch-b" ? ["watch-group"] : []})));
    }
    return Response.json(await store.roster());
  }
  if (path === "/fixture-withdraw") { await store.uninstall(fixtureId); return Response.json(await store.roster()); }
  if (path === "/fixture-branch-added") {
    const manifest = { ...extensionPackageFixtureV1().manifest, extensionId: "branch-fresh", directoryName: "🍃️fresh", version: "1.0.0" };
    await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest, tags: ["watch-group"] })));
    return Response.json(await store.roster());
  }
  if (path === "/fixture-pair/install" || path === "/fixture-pair/mixed") {
    const pair = path.endsWith("install") ? [[fixtureId,"🧩️s","2.0.0"],[fixtureId+"-other","🧪️t","2.0.0"]] : [[fixtureId,"🧩️s","3.0.0"]];
    for (const [extensionId,directoryName,version] of pair) {
      const manifest = { ...extensionPackageFixtureV1().manifest, extensionId, directoryName, version };
      await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest })));
    }
    if (path.endsWith("mixed")) await store.uninstall(fixtureId+"-other");
    return Response.json(await store.roster());
  }
  if (path.startsWith("/fixture-store/")) {
    const version = path.slice("/fixture-store/".length);
    if (!versions.includes(version)) return new Response(null, { status: 404 });
    const manifest = { ...extensionPackageFixtureV1().manifest, extensionId: fixtureId, directoryName: "🧩️s", version };
    await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest })));
    return Response.json(await store.roster());
  }
  const packagePrefix = EXTENSION_STATIC_ROUTE + "/" + EXTENSION_PACKAGE_DIRECTORY + "/";
  if (path.startsWith(packagePrefix)) {
    const parts = path.slice(packagePrefix.length).split("/");
    const [directory, digest, file] = parts;
    if (parts.length !== 3 || !(["🧩️s", "🧪️t", "🧮️p", "🪴️a", "🧭️b"].includes(directory)) || !/^[a-f0-9]{64}$/u.test(digest ?? "") || file !== "🔣️.json" && file !== COMPONENT_RECEIPT_FILE) return new Response(null, { status: 404 });
    if (heldDescriptor && !heldDescriptor.claimed && file === "🔣️.json") { const held = heldDescriptor; held.claimed = true; held.entered.resolve(); await held.released.promise; }
    if (optionalDescriptor && directory === "🧭️b" && file === "🔣️.json") { optionalDescriptor = false; const descriptor = await Bun.file(join(installRoot, EXTENSION_PACKAGE_DIRECTORY, directory, digest!, file)).json(); descriptor.manifest.dependencies.push({pluginId:"optional-missing",version:"=1.0.0",activation:"on-demand"}); return Response.json(descriptor); }
    if (corruptDescriptor && directory === "🪴️a" && file === "🔣️.json") { corruptDescriptor = false; const descriptor = await Bun.file(join(installRoot, EXTENSION_PACKAGE_DIRECTORY, directory, digest!, file)).json(); descriptor.manifest.version = "2.0.0"; return Response.json(descriptor); }
    return new Response(Bun.file(join(installRoot, EXTENSION_PACKAGE_DIRECTORY, directory, digest!, file)));
  }
  const [, fixture, version, file] = path.split("/");
  hits.push(path);
  if (fixture !== "fixture" || !version || !versions.includes(version)) return new Response(null, { status: 404 });
  if (file === "🔣️.json") return Response.json({
    packageId: "semio:" + fixtureId,
    manifest: { pluginId: fixtureId, version, label: "Fixture extension", apps: [], examples: [], dependencies: [] },
  }, { headers: { "Cache-Control": "no-store" } });
  if (file === COMPONENT_RECEIPT_FILE) return new Response(encodeComponentReceiptV1(componentReceiptValueV1({
    schema: COMPONENT_RECEIPT_SCHEMA_ID, target: COMPONENT_TARGET, profile: "release", pluginId: fixtureId, packageId: "semio:" + fixtureId,
    wasmSha256: fixtureDigest, semanticDescriptorSha256: fixtureDigest, sourceTreeDigest: fixtureDigest, provenanceSha256: fixtureDigest,
    wasmBytes: 64, toolchain: "rustc 1.94.0 (" + "a".repeat(40) + ")",
  })), { headers: { "Content-Type": "application/json", "Cache-Control": "no-store" } });
  return new Response(null, { status: 404 });
}});
try {
  const executablePath = Bun.argv.find(arg => arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
  const browser = await launchChromium({ executablePath, timeout: 10_000 });
  try {
    const page = await browser.newPage();
    const otherPage = await browser.newPage();
    await otherPage.goto(server.url.href, { timeout: 10_000 });
    await page.exposeFunction("fixtureMutateOtherTab", async () => otherPage.evaluate(async () => { const response = await fetch("/fixture-store/2.0.0"); if (!response.ok) throw new Error("external Store update failed"); }));
    await page.goto(server.url.href, { timeout: 10_000 });
    await page.exposeFunction("fixtureMutateGroup", async () => otherPage.evaluate(async () => { const response = await fetch("/fixture-store/1.0.0"); if (!response.ok) throw new Error("external group update failed"); }));
    const answer = await page.evaluate(async () => {
      const { createWgpuPageHostIo } = await import("/host.js");
      const hostIo = createWgpuPageHostIo();
      const worker = new Worker("/probe.js", { type: "module" });
      try {
        return await new Promise<Record<string, string>>((accept, reject) => {
          const signal = AbortSignal.timeout(10_000);
          signal.addEventListener("abort", () => reject(signal.reason), { once: true });
          let heldStock: { request: bigint } | undefined;
          worker.addEventListener("message", event => {
            if (event.data?.kind === "original-stock-request") { heldStock = event.data; worker.postMessage({ kind: "fixture-original-seen", command: event.data.command }); }
            if (event.data?.kind === "fixture-stock-release" && heldStock) worker.postMessage({ kind: "original-stock-result", version: 1, request: heldStock.request, accepted: false, refusal: "fixture-stock-refused" });
            if (event.data?.kind === "host-io") void hostIo(event.data.request, event.data.bytes).then(json => worker.postMessage({kind:"host-io-result",lifecycle:event.data.lifecycle,requestId:event.data.requestId,json}), reject);
            if (event.data?.kind === "fixture-group-mutate") void (globalThis as any).fixtureMutateGroup().then(() => worker.postMessage({kind:"fixture-group-changed"}), reject);
            if (event.data?.kind === "fixture-external-mutate") void (globalThis as any).fixtureMutateOtherTab().then(() => worker.postMessage({ kind: "fixture-external-complete" }), reject);
            if (event.data?.kind === "extension-proof-result") accept(event.data.observation);
          }, { signal });
          worker.addEventListener("error", event => reject(Error(event.message)), { once: true, signal });
        });
      } finally { worker.terminate(); }
    });
    assert.equal(answer.failure, undefined, answer.failure);
    const oracle = new Database(":memory:");
    try {
      const decide = oracle.query<{ guard: string | null }, [number, string]>("SELECT CASE WHEN ?1 THEN 'extension-store.owner-active: ' || ?2 ELSE NULL END AS guard");
      for (const row of openingCases) assert.equal(decide.get(Number(row.active), fixtureId)?.guard, row.unload, row.phase);
    } finally { oracle.close(); }
    assert.deepEqual(answer, {
      staged: "plugin-publication.unavailable", firstVersion: "1.0.0",
      invalid: "extension-install.version: expected 2.0.0, received 1.0.0",
      firstAfterRefusal: "program fixture-extension: no actor for instance -1 (createApp not called, or already destroyed)",
      cancelledCommit: "extension-install.settled",
      firstAfterCancellation: "program fixture-extension: no actor for instance -1 (createApp not called, or already destroyed)",
      replacementVersion: "2.0.0",
      oldAfterSwap: "plugin-publication.unavailable", racingCommit: "extension-install.settled",
      replacementAfterRetire: "plugin-publication.unavailable",
      staleGroup: "plugin-reload.store-roster-changed", discardedSnapshot: true, conflictingRevision: "extension-store.revision-conflict", groupSource: "store", groupVersion: "3.0.0",
      uncheckedGroup: "plugin-reload.store-roster-unverified",
      idleStoreOwners: [],
      retireGroup: [[fixtureId], null], retiredGroupHandle: "plugin-publication.unavailable", suppressed: true, restored: true,
      openingOwners: openingCases[0]!.owners, originalCommand: "admit", openingUnload: openingCases[0]!.unload, openingSwap: openingCases[0]!.swap, openingDeltaSwap: openingCases[0]!.unload, retainedOpeningOwner: openingCases[0]!.owners, openingFailure: "fixture-stock-refused", settledOwners: openingCases[1]!.owners, settledRetirement: [[fixtureId], openingCases[1]!.unload],
      unverifiedWithdrawal: "plugin-reload.store-roster-unverified", withdrawnOwner: "plugin-publication.unavailable", withdrawalSuppressed: false,
      mixedVersion: "3.0.0", mixedOldFirst: "plugin-publication.unavailable", mixedOldSecond: "plugin-publication.unavailable", mixedSuppression: [false, false], responsive: true, unrelatedCancellation: false, cancelledSlow: true, manualPreempted: true, slowRejected: true, manualCancelled: true, manualRetryReady: true, manualRejected: true,
      staleCandidateVersion: "3.0.0", durableAfterExternal: "2.0.0", retainedGenerationVersion: "3.0.0", oldSnapshotCommitted: true, rosterAdvanced: true, convergedVersion: "2.0.0", staleBridgeAfterConvergence: "plugin-publication.unavailable", blockedBranch: "plugin-install.suppressed-prerequisite: branch-prerequisite", groupIds: ["branch-a", "branch-b"], groupDependencies: ["space", "branch-prerequisite"], groupOwnersMatch: true, staleProjectionGroup: "plugin-reload.store-roster-changed", partialFailures: [{id:"branch-prerequisite",error:"plugin-install.suppressed-prerequisite: branch-prerequisite"}], unsafePartial: "plugin-reload.incomplete-subset: branch-prerequisite", healthyBranchVersion: "1.0.0", projectedDependencies: ["space"], healthyPackage: "semio:branch-b", healthyComponent: branchComponentHash, prerequisiteStillSuppressed: true, corruptFailures: [{id:"branch-a",error:"plugin-reload.store-identity: branch-a"}],
      selectedBeforeUnload: ["branch-a", "branch-b"],
      freshUnloadMembers: ["branch-a", "branch-b", "branch-fresh"],
      mixedRetirement: [["branch-b", "branch-a", "branch-fresh"], null],
      mixedRetirementOwner: "plugin-publication.unavailable",
      mixedRetirementSuppressed: [true, true, true],
      dormantActivation: "plugin-install.suppressed: branch-fresh",
    });
    assert(hits.length >= 8);
    assert(hits.every(path => path.endsWith("/🔣️.json") || path.endsWith("/" + COMPONENT_RECEIPT_FILE)), JSON.stringify(hits));
    console.log("The declared worker in Chromium exercised extension staging, Store group operations, active owner protection, mixed Store deltas, held descriptor cancellation and cross-tab snapshot convergence; no guest executed");
    console.log("Frame worker SHA-256", createHash("sha256").update(content).digest("hex"));
  } finally { await browser.close(); }
} finally {
  await server.stop(true);
  rmSync(installRoot, { recursive: true, force: true });
}
