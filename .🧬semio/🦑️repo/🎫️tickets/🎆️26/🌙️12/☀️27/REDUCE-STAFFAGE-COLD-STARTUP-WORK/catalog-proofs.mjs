/** 🩺️ Records successful release validator results against the exact text each worker checked. */
import { createHash } from "node:crypto";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Worker } from "node:worker_threads";

const [list, output] = process.argv.slice(2);
const files = (await readFile(list, "utf8")).trim().split("\n").filter(Boolean);
const validator = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts");
const digest = text => createHash("sha256").update(text).digest("hex");
await mkdir(output, { recursive: true });
let cursor = 0;
let done = 0;
let failures = 0;

async function scan() {
  const thread = new Worker(validator, { execArgv: ["--experimental-transform-types", "--disable-warning=ExperimentalWarning"] });
  try {
    for (let id = cursor++; id < files.length; id = cursor++) {
      const file = files[id];
      const text = await readFile(file, "utf8");
      const revision = "sha256:" + digest(text.replaceAll("\r\n", "\n"));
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
      if (issues.length) {
        failures++;
        console.error(JSON.stringify({ file, revision, issues }));
      } else {
        await writeFile(join(output, digest(revision + "[]")), JSON.stringify({ revision, issues }));
      }
      if (++done % 25 === 0 || done === files.length) console.log(JSON.stringify({ checked: done, total: files.length, failures }));
    }
  } finally { await thread.terminate(); }
}
await Promise.all(Array.from({ length: 3 }, scan));
if (failures) process.exitCode = 1;
