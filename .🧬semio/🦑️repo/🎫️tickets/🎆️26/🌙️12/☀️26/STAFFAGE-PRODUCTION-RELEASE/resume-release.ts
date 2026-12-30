/** 🧰️ Resumes bundling with proofs produced by this ticket's completed catalog pass. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Worker } from "node:worker_threads";
import { defineConfig, type PluginOption } from "vite";
import config from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts";
import { staffageAssetVitePlugin, staffageRevision } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import type { FindingsThread } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🟦️.ts";

const workerPath = resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts");

function proofThread(proofs: string): FindingsThread {
  let native: Worker | undefined;
  let answer: Parameters<FindingsThread["listen"]>[0];
  let failure: Parameters<FindingsThread["listen"]>[1];
  return {
    post(question) {
      const revision = staffageRevision(question.text);
      const key = createHash("sha256").update(revision + "[]").digest("hex");
      const file = join(proofs, key);
      if (existsSync(file)) {
        const proof = JSON.parse(readFileSync(file, "utf8")) as { revision?: string; issues?: unknown };
        if (proof.revision === revision && Array.isArray(proof.issues) && proof.issues.length === 0) {
          queueMicrotask(() => answer({ id: question.id, issues: [] }));
          return;
        }
      }
      if (!native) {
        native = new Worker(workerPath, { execArgv: ["--experimental-transform-types", "--disable-warning=ExperimentalWarning"] });
        native.on("message", answer);
        native.on("error", failure);
        native.on("exit", (code) => { if (code !== 0) failure(new Error(`The validation worker exited with code ${code}`)); });
      }
      native.ref();
      native.postMessage(question);
    },
    listen(onAnswer, onFailure) { answer = onAnswer; failure = onFailure; },
    end() { void native?.terminate(); },
    hold(busy) { if (busy) native?.ref(); else native?.unref(); },
  };
}

export default defineConfig((environment) => {
  const proofs = process.env.STAFFAGE_RELEASE_PROOFS;
  if (environment.command !== "build" || environment.mode !== "release" || !proofs) throw new Error("The release recovery build requires its local proof spool");
  const authored = config(environment);
  const asset = staffageAssetVitePlugin(true, {
    deferred: true,
    threads: 2,
    thread: () => proofThread(proofs),
    onChecked: (count) => { if (count % 50 === 0) console.log(`Staffage catalog: ${count} assets checked or confirmed`); },
  });
  return {
    ...authored,
    plugins: authored.plugins.map((plugin) => plugin.name === "staffage-asset-payload" ? asset : plugin) as PluginOption[],
    build: { ...authored.build, minify: false, reportCompressedSize: false },
  };
});
