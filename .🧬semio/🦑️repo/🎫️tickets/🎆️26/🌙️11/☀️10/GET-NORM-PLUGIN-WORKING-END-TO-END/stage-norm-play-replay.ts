import { mkdir, readFile, readdir, rm } from "node:fs/promises";
import { randomBytes } from "node:crypto";
import { basename, dirname, join } from "node:path";
import { activationSourceFreshnessDirectory, nextActivationReceipt, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationArtifactDigestV1, activationComponentDigestV1, activationSupportDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { fontAssetPublicationRootV1 } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/📦️publication/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { claimServeInstanceV1, releaseServeInstanceV1, seedServeInstanceV1, serveInstanceLayoutV1, SERVE_INSTANCE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";
import { writeStagedSourceFreshness } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🔍️freshness/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, componentProfileV1, componentReceiptValueV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { playScopeTargets, playRuntimeComponentIds } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🟦️.ts";
import { playActivationComponents } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/♻️activation/🟦️.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";
import { publishedModules, root } from "./guarded-play.ts";
import { normReplayComponentsV1, requireNormReplayContentsV1 } from "./norm-replay-cohort.ts";

/** 🎚️ Selects the published guest profile for the private Play host. */
export const normReplayProfile = () => componentProfileV1(process.env.NORM_PLAY_REPLAY_PROFILE ?? "prototype");

/** 📸️ Seeds and verifies a private Standards instance from one attested component cohort. */
export async function stageNormPlayReplay(sourceRoot: string, port: number, signal: AbortSignal) {
  const { digest } = await holdNormSourceSnapshot(sourceRoot);
  const scope = "standards";
  const profile = normReplayProfile();
  const catalogIds = playRuntimeComponentIds(playScopeTargets(scope)).sort(), expected = normReplayComponentsV1(undefined);
  if (catalogIds.join() !== expected.join()) throw Error("Unexpected Standards replay closure: " + catalogIds.join(", "));
  const ids = normReplayComponentsV1(process.env.NORM_PLAY_REPLAY_COHORT);
  const selected = (await publishedModules(join(root, ".cache/b/p/m/browser", profile))).filter(row => ids.includes(row.pluginId));
  const verdicts = await inspectNormSourceCohort(ids, selected, sourceRoot);
  if (verdicts.some(row => row.verdict?.kind !== "current")) throw Error("Every replay module must attest the same checkout");
  const owner = `norm-replay-${process.pid}-${digest.slice(0, 12)}-${randomBytes(8).toString("hex")}`;
  const layout = serveInstanceLayoutV1(root, owner, scope, profile);
  if (claimServeInstanceV1(layout, { version: 1, owner, variant: scope, profile, pid: process.pid,
    port, origin: `http://127.0.0.1:${port}`, state: "starting", startedAtMs: Date.now() }).role !== "holder") throw Error("Replay instance is already held");
  const close = async () => {
    try {
      await Promise.all([layout.modules, layout.activation, layout.extensions, join(layout.root, "🔖️")].map(path => rm(path, { recursive: true, force: true })));
    } finally { releaseServeInstanceV1(layout, process.pid); }
  };
  try {
    const directories = new Map(selected.map(row => [row.pluginId, row.directory]));
    const shared = dirname(selected[0]!.directory);
    const components = playActivationComponents(sourceRoot, new Map(), ids);
    const products = repositoryCachePartitionRootDataV1(root, "products");
    const fontAsset = join(fontAssetPublicationRootV1(products, "prototype"), FONT_ASSET);
    const supportDigest = await activationSupportDigestV1(shared, fontAsset, signal);
    const checks = new Map<string, Buffer>();
    const moduleDigests = new Map<string, string>();
    const rows = [];
    for (const component of components) {
      signal.throwIfAborted();
      const directory = directories.get(component.pluginId)!;
      if (component.role !== "plugin" || basename(directory) !== component.directoryName || dirname(directory) !== shared) throw Error("Replay module identity mismatch");
      const bytes = await readFile(join(directory, COMPONENT_RECEIPT_FILE));
      const receipt = componentReceiptValueV1(JSON.parse(bytes.toString("utf8")));
      if (receipt.pluginId !== component.pluginId || receipt.profile !== profile) throw Error(`Replay receipt profile or identity mismatch for ${component.pluginId}`);
      checks.set(component.pluginId, bytes);
      const digest = await activationComponentDigestV1(directory, signal);
      moduleDigests.set(component.pluginId, digest);
      rows.push({ pluginId: component.pluginId, artifactSha256: activationArtifactDigestV1(supportDigest, digest),
        sourceContentSha256: await writeStagedSourceFreshness(activationSourceFreshnessDirectory(layout.root, component.pluginId), component.sourceRoot, signal) });
    }
    await mkdir(layout.activation, { recursive: true });
    const names = new Map(components.map(row => [row.pluginId, row.directoryName]));
    const receipt = nextActivationReceipt(scope, profile, rows);
    const staged = await seedServeInstanceV1(layout, { sourceModuleRoot: shared, sourceReceipt: receipt, directoryName: id => names.get(id)!, fontAsset, signal });
    if (await activationSupportDigestV1(layout.modules, fontAsset, signal) !== supportDigest) throw Error("Replay support changed during staging");
    for (const row of staged) {
      const directory = join(layout.modules, names.get(row.pluginId)!);
      if (row.artifactSha256 !== moduleDigests.get(row.pluginId) ||
          !checks.get(row.pluginId)!.equals(await readFile(join(directory, COMPONENT_RECEIPT_FILE))) ||
          readComponentSourceVerdictV1(directory, sourceRoot).kind !== "current") throw Error(`Replay copy failed receipt verification for ${row.pluginId}`);
    }
    requireNormReplayContentsV1(await readdir(layout.modules), [...names.values()], SERVE_INSTANCE_POLICY_V1.sharedDirectories);
    const active = readActivationReceipt(layout.activation);
    if (active.plugins.map(row=>row.pluginId).sort().join() !== [...ids].sort().join()) throw Error("Replay activation contains unselected components");
    console.log(`Standards replay uses ${profile} components ${ids.join(",")} from snapshot ${digest}`);
    return { sourceRoot, moduleRoot: layout.modules, activation: { receiptDirectory: layout.activation,
      extensionsDirectory: layout.extensions, extensionDirectories: new Map<string, string>(), receipt: active }, close };
  } catch (error) {
    await close();
    throw error;
  }
}
