// 🧮 Collects independently validated fixture derivations without changing live files.
import { mkdir, readFile, writeFile } from "node:fs/promises";
const scripts = ["SELECTED-MEDIA-V27-COMPILED-DEPENDENCIES.mjs", "SELECTED-MEDIA-V27-BOOTSTRAP-PROBE.mjs", "SELECTED-MEDIA-V27-GENERATION-STAGE.mjs", "SELECTED-MEDIA-V27-DOCUMENT-OPEN.mjs", "SELECTED-MEDIA-V27-EXECUTION-LEASE.mjs", "SELECTED-MEDIA-GIS-REGENERATE.mjs"];
const files = {};
for (const script of scripts) {
  const worker = new Worker(new URL("./SELECTED-MEDIA-V27-DERIVATION-WORKER.mjs", import.meta.url));
  const result = await new Promise((resolve, reject) => {
    worker.onmessage = ({ data }) => resolve(data);
    worker.onerror = reject;
    worker.postMessage(`./${script}`);
  });
  worker.terminate();
  if (result.error) throw Error(`${script}: ${result.error}`);
  if (!result.files) throw Error(`${script}: missing output`);
  for (const [path, pair] of Object.entries(result.files)) {
    if (path in files || pair.before === pair.after || await readFile(path, "utf8") !== pair.before) throw Error(`invalid or duplicate derivation: ${path}`);
    files[path] = pair;
  }
}
if (Object.keys(files).length !== 13) throw Error("unexpected derived file inventory");
const directory = new URL("./🗑️generated/", import.meta.url);
await mkdir(directory, { recursive: true });
await writeFile(new URL("SELECTED-MEDIA-V27-DERIVATIONS.json", directory), JSON.stringify(files, null, 2) + "\n");
console.log(`validated ${scripts.length} independent derivations for ${Object.keys(files).length} live files; wrote ticket artifact only`);
