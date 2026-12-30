/** 🩺️ Run the release validator on changed base assets and inventory all rejections. */
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { Worker } from "node:worker_threads";

const queue = (await readFile(process.argv[2], "utf8")).trim().split("\n").filter(Boolean);
const validator = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts");
let sequence = 0;
async function scan() {
  const thread = new Worker(validator, { execArgv: ["--experimental-transform-types", "--disable-warning=ExperimentalWarning"] });
  try {
    for (let file = queue.shift(); file; file = queue.shift()) {
      const text = await readFile(file, "utf8");
      const id = sequence++;
      const issues = await new Promise((accept, reject) => {
        function receive(answer) {
          if (answer.id !== id || !answer.issues) return;
          thread.off("message", receive);
          thread.off("error", reject);
          accept(answer.issues);
        }
        thread.on("message", receive);
        thread.once("error", reject);
        thread.postMessage({ id, text });
      });
      console.log(JSON.stringify({ file, issues }));
    }
  } finally {
    await thread.terminate();
  }
}
await Promise.all(Array.from({ length: 3 }, scan));
