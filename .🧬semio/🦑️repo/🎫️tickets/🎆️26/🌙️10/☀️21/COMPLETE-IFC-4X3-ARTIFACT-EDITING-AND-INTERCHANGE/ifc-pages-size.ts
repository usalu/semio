import { readdir, lstat, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

export const IFC_PAGES_REQUIRED_MARKERS = ["index.html", "404.html", ".nojekyll"] as const;

/** 📦 Checks the prepared site against its asset budget and GitHub's regular Git file limit. */
export async function inspectIfcPagesCandidate(directory: string) {
  const root = resolve(directory);
  const site = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏗️stdio-ifc/🌐️site/🔣️.json", import.meta.url), "utf8"));
  assert.ok((await lstat(root)).isDirectory(), "Candidate must be a physical directory");
  for (const marker of IFC_PAGES_REQUIRED_MARKERS) {
    assert.ok((await lstat(join(root, marker))).isFile(), `Candidate lacks a regular ${marker}`);
  }
  const pending = [root];
  let total = 0, count = 0, largest = { path: "", bytes: 0 };
  while (pending.length) {
    const folder = pending.pop()!;
    for (const entry of await readdir(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) pending.push(path);
      else if (entry.isFile()) {
        const info = await lstat(path);
        assert.ok(info.isFile(), `Unexpected candidate entry ${path}`);
        count++;
        total += info.size;
        if (info.size > largest.bytes) largest = { path, bytes: info.size };
        assert.ok(info.size <= 100 * 1024 * 1024, `GitHub file limit exceeded by ${path} (${info.size} bytes)`);
      } else throw new Error(`Unexpected candidate entry ${path}`);
    }
  }
  assert.ok(total <= site.budgetBytes, `Site budget exceeded (${total}/${site.budgetBytes} bytes)`);
  return { root, count, total, budget: site.budgetBytes, largest };
}

if (import.meta.main) {
  const directory = process.argv[2];
  assert.ok(directory, "Pass the exact candidate directory");
  console.log(JSON.stringify(await inspectIfcPagesCandidate(directory)));
}
