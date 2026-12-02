#!/usr/bin/env repo
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { componentPassPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { withComponentModelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts";
import { componentStageTargetV1, settleComponentDescriptorV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import { DESCRIPTOR_JSON_FILENAME, DESCRIPTOR_PACK_FILENAME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts";
import { COMPONENT_RECEIPT_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { COMPONENT_SOURCES_FILE, parseComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { publishedModules, root } from "./guarded-play.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";

const ids = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"];

/** 🧾️ Requires all five active prototype model and browser publications to attest the selected sources. */
async function currentModules(sourceRoot = root) {
  const active = await publishedModules();
  const verdicts = await inspectNormSourceCohort(ids, active, sourceRoot);
  const unavailable = verdicts.filter(result => result.verdict?.kind !== "current");
  if (unavailable.length) throw Error(`Current Norm component receipts required: ${unavailable.map(row => row.pluginId).join(", ")}`);
  return new Map(active.filter(row => ids.includes(row.pluginId)).map(row => [row.pluginId, row.directory]));
}

/** 🛂️ Refreshes owner declarations from retained models whose receipts also prove live browser bytes. */
class RefreshNormDescriptors extends BundleScript {
  async run(args: string[]): Promise<void> {
    const apply = args.length === 1 && args[0] === "--apply";
    const snapshot = args.length === 2 && args[0] === "--snapshot-root" ? args[1] : undefined;
    if (args.length && !apply && !snapshot) throw Error("Usage: refresh [--apply | --snapshot-root <verified-checkout>]");
    if (snapshot) console.log(`Snapshot ${(await holdNormSourceSnapshot(snapshot)).digest}`);
    const directories = await currentModules(snapshot);
    const plan = componentPassPlanV1(this.repoRoot, new Set(ids), "prototype");
    const targets = plan.passes.flatMap(pass => pass.packages.map(row => componentStageTargetV1(this.repoRoot, row.manifest)));
    const control = scriptCompilerAdmissionControlV1(this.invocation, "component:descriptor-refresh", 0);
    const rows = [];
    for (const target of targets) {
      const directory = directories.get(target.pluginId)!;
      const intent = { version: 1, mode: "prototype", pluginId: target.pluginId, cratePath: target.cratePath } as const;
      rows.push(await withComponentModelV1(this.repoRoot, this.invocation, intent, control, async model => {
        const [rawReceipt, activeReceipt, jsonBytes, packBytes, rawSources] = await Promise.all([
          readFile(model.receiptPath), readFile(join(directory, COMPONENT_RECEIPT_FILE)), readFile(model.descriptor), readFile(model.descriptorPack), readFile(join(directory, COMPONENT_SOURCES_FILE), "utf8"),
        ]);
        const sources = parseComponentSourcesV1(rawSources);
        if (!rawReceipt.equals(activeReceipt) || sources.sourceTreeDigest !== model.receipt.sourceTreeDigest) throw Error(`${target.pluginId}: retained model differs from the active browser receipt`);
        await model.recheck();
        const paths = [DESCRIPTOR_JSON_FILENAME, DESCRIPTOR_PACK_FILENAME].map(name => relative(this.repoRoot, join(target.ownerRoot, name)).split(/[\\/]/u).join("/"));
        return { target, directory, sourcePaths: sources.rows.map(([path]) => path), paths, rawReceipt, emission: { jsonBytes, packBytes }, semanticDigest: model.receipt.semanticDescriptorSha256 };
      }));
    }
    const latest = await currentModules(snapshot);
    for (const row of rows) {
      if (latest.get(row.target.pluginId) !== row.directory || !row.rawReceipt.equals(await readFile(join(row.directory, COMPONENT_RECEIPT_FILE)))) throw Error(`${row.target.pluginId}: active receipt changed`);
    }
    const ownerPaths = new Set(rows.flatMap(row => row.paths));
    for (const row of rows) {
      const observed = row.sourcePaths.find(path => ownerPaths.has(path));
      if (observed && apply) throw Error(`${row.target.pluginId}: changing ${observed} requires a new component build`);
    }
    for (const { target, directory, emission, semanticDigest } of rows) {
      const drift = apply ? settleComponentDescriptorV1(this.repoRoot, target, { profile: "prototype", directory }, emission, "write") : [];
      console.log(`${target.pluginId} ${semanticDigest}${apply ? ` ${drift.length} changed descriptor paths` : " verified retained pair"}`);
    }
    if (apply) await currentModules();
  }
}

if (import.meta.main) {
  const router = new ScriptRouter(import.meta.dirname).register("refresh", RefreshNormDescriptors);
  await receiveScriptProcessInvocation(process.env, invocation => runScriptMain(router, { invocation }));
}
