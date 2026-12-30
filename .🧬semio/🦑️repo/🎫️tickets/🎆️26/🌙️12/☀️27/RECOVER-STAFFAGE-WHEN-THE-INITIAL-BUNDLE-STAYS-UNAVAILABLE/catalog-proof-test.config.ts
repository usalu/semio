/** 🧪️ Runs the authored catalog integration test with the release's already validated revisions. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { defineConfig, type Plugin } from "vitest/config";
import original from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";
import { staffageAssetVitePlugin, staffageRevision } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import type { FindingsThread } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🟦️.ts";

const proofs = process.env.STAFFAGE_RELEASE_PROOFS;
if (!proofs) throw new Error("STAFFAGE_RELEASE_PROOFS must name the verified release proofs");

function proofThread(directory: string): FindingsThread {
  let answer: Parameters<FindingsThread["listen"]>[0];
  return {
    listen(onAnswer) { answer = onAnswer; },
    post(question) {
      const revision = staffageRevision(question.text);
      const key = createHash("sha256").update(revision + "[]").digest("hex");
      const proof = JSON.parse(readFileSync(join(directory, key), "utf8")) as { revision: string; issues: unknown[] };
      if (proof.revision !== revision || proof.issues.length !== 0) throw new Error("Invalid archived proof for " + revision);
      queueMicrotask(() => answer({ id: question.id, issues: [] }));
    },
    end() {},
    hold() {},
  };
}

const assetPlugin = staffageAssetVitePlugin(true, { threads: 2, thread: () => proofThread(proofs) });
export default defineConfig({
  ...original,
  plugins: original.plugins?.map((plugin) => plugin && !Array.isArray(plugin) && "name" in plugin && plugin.name === assetPlugin.name ? assetPlugin as unknown as Plugin : plugin),
});
