import { mkdir, readFile, writeFile } from "node:fs/promises";
import { relative, resolve, sep } from "node:path";

export function editorTransferTrace(root) {
  const entries = new Map();
  return {
    record(path, bytes, prefill) {
      const key = relative(root, path).split(sep).join("/");
      const entry = entries.get(key) ?? { path: key, bytes, prefill: 0, ordinary: 0 };
      entry[prefill ? "prefill" : "ordinary"]++;
      entries.set(key, entry);
    },
    files() {
      return [...entries.keys()].sort().map((key) => ({ ...entries.get(key) }));
    },
    summary() {
      let prefillBytes = 0, ordinaryBytes = 0, duplicateResponseBytes = 0;
      for (const { bytes, prefill, ordinary } of entries.values()) {
        prefillBytes += bytes * prefill;
        ordinaryBytes += bytes * ordinary;
        duplicateResponseBytes += bytes * (prefill + ordinary - 1);
      }
      return { responseFiles: entries.size, responseBytes: prefillBytes + ordinaryBytes, prefillBytes, ordinaryBytes, duplicateResponseBytes };
    },
  };
}

export function browserProofName(build, scope = "stage") {
  if (!/^[\da-f]{16}$/u.test(build)) throw new Error("The browser proof requires the site's published build ID.");
  if (scope !== "stage" && scope !== "pages") throw new Error("The browser proof scope must be stage or pages.");
  return scope === "stage" ? `proof-${build}` : `proof-${build}-pages`;
}

export async function publishBrowserProof(site, files) {
  const { build } = JSON.parse(await readFile(resolve(site, "🔣️site.json"), "utf8"));
  const root = resolve(import.meta.dirname, "🗑️generated", browserProofName(build, process.env.SEMIO_BROWSER_PROOF_SCOPE));
  await mkdir(root, { recursive: true });
  await Promise.all(Object.entries(files).map(([name, bytes]) => writeFile(resolve(root, name), bytes)));
  return root;
}
