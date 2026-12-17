/** 🪞 Retains the generated-output-free projection of an exact BIM checkout. */

import { once } from "node:events";
import {
  withProjectedCheckoutSnapshotV1,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const sourceDigest = process.argv[2];
if (!sourceDigest || !/^[a-f0-9]{64}$/u.test(sourceDigest)) throw new Error("An exact parent checkout digest is required");

const controller = new AbortController();
const stop = () => controller.abort();
const done = once(controller.signal, "abort");
const deadline = setTimeout(stop, 45 * 60_000);
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

let lastProgress = 0;
try {
  await withProjectedCheckoutSnapshotV1({
    workspace: process.cwd(),
    sourceDigest,
    signal: controller.signal,
    onProgress: progress => {
      controller.signal.throwIfAborted();
      const now = Date.now();
      if (now - lastProgress < 15_000) return;
      lastProgress = now;
      console.log(JSON.stringify({ status: "projecting", sourceDigest, progress }));
    },
  }, async snapshot => {
    console.log(JSON.stringify({
      status: "held",
      sourceDigest,
      sourceRoot: snapshot.root,
      digest: snapshot.digest,
      pid: process.pid,
    }));
    await done;
  });
} catch (error) {
  if (error !== controller.signal.reason) throw error;
} finally {
  clearTimeout(deadline);
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
