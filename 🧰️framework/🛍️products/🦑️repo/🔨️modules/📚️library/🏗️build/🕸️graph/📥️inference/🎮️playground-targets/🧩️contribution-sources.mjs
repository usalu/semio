import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ownedDevPath, parseDevContribution } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import { resolveDevContributionFile } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";

/** 🧩️ Collects an owner's declared files before one playground receives runtime admission. */
export function contributionSourcesV1(workspace, path, io = { existsSync, readFileSync }) {
  if (path === undefined) return { sources: [] };
  const manifest = ownedDevPath(path), sources = [manifest];
  if (!io.existsSync(join(workspace, manifest))) return { sources };
  const contribution = parseDevContribution(JSON.parse(io.readFileSync(resolveDevContributionFile(workspace, manifest), "utf8")));
  sources.push(contribution.viteConfig, ...(contribution.releaseViteConfig === undefined ? [] : [contribution.releaseViteConfig]), contribution.browserEntry, ...(contribution.site === undefined ? [] : [contribution.site]));
  return { manifest, contribution, sources };
}

/** 🔒️ Resolves every admitted declaration inside its real contribution owner. */
export function verifyContributionSourcesV1(workspace, row) {
  if (!row.contribution) return;
  for (const path of row.sources) resolveDevContributionFile(workspace, path, row.contribution.ownerRoot);
}
