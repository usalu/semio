#!/usr/bin/env repo
import { lstat } from "node:fs/promises";
import { basename, join } from "node:path";
import { checkoutSnapshotOfV1, holdCheckoutSnapshotV1, requireCheckoutSnapshotRootV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { componentProfileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { publishedModules, root } from "./guarded-play.ts";

/** 🎚️ Selects the published guest profile for the private Play host. */
export const normReplayProfile = () => componentProfileV1(process.env.NORM_PLAY_REPLAY_PROFILE ?? "prototype");

/** 🗂️ Locates the browser publication for one validated replay profile. */
export const normReplayBrowserRoot = (profile?: string) => join(root, ".cache", "b", "p", "m", "browser", componentProfileV1(profile ?? "prototype"));

const defaults = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"];

/** 📸️ Holds one verified physical checkout for a read-only receipt comparison. */
export async function holdNormSourceSnapshot(snapshot: string, owner = process.pid) {
  if (!checkoutSnapshotOfV1(snapshot, root) || !(await lstat(snapshot)).isDirectory()) throw Error("A managed checkout snapshot is required");
  await holdCheckoutSnapshotV1(root, basename(snapshot), process.env, owner);
  return requireCheckoutSnapshotRootV1(snapshot, root);
}

/** 🌳️ Matches active browser modules to the source digests in their receipts and the selected checkout. */
export async function inspectNormSourceCohort(selected: readonly string[], active?: Awaited<ReturnType<typeof publishedModules>>, sourceRoot = root) {
  const receipts = active ?? await publishedModules();
  return selected.map(pluginId => {
    const candidates = receipts.filter(receipt => receipt.pluginId === pluginId);
    const [candidate] = candidates;
    if (candidates.length !== 1 || !candidate) return { pluginId, activeBrowserModules: candidates.length };
    return { pluginId, wasmSha256: candidate.wasmSha256, verdict: readComponentSourceVerdictV1(candidate.directory, sourceRoot) };
  });
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  if (args[0] === "--hold-for") {
    const owner = Number(args[1]);
    if (args.length !== 3 || !Number.isSafeInteger(owner) || owner < 2) throw Error("Pass the release process ID and snapshot path");
    const { digest } = await holdNormSourceSnapshot(args[2]!, owner);
    console.log(JSON.stringify({ snapshot: digest, owner }));
  } else {
    let sourceRoot = root;
    if (args[0] === "--snapshot-root") {
      const snapshot = args[1];
      if (!snapshot) throw Error("A managed checkout snapshot is required");
      const { digest } = await holdNormSourceSnapshot(snapshot);
      console.log(JSON.stringify({ snapshot: digest }));
      sourceRoot = snapshot;
      args.splice(0, 2);
    }
    if (new Set(args).size !== args.length || args.some(id => !defaults.includes(id))) {
      throw Error("Pass one or more distinct Norm plugin IDs");
    }
    const active = await publishedModules(normReplayBrowserRoot(normReplayProfile()));
    for (const result of await inspectNormSourceCohort(args.length ? args : defaults, active, sourceRoot)) {
      console.log(JSON.stringify(result));
      if (result.verdict?.kind !== "current") process.exitCode = 1;
    }
  }
}
