import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { siteModuleRouteV1 } from "./bim-site-route.mjs";

const names = ["🧾️receipt.json", "🧾️sources.json", "🔣️.json", "🧾️transpile.json"];
const limit = 32 * 1024 * 1024;

/** 📦 Projects verified publication metadata from one sealed compact candidate. */
export async function projectCandidatePublicationV1(candidate, pin, release, output, signal) {
  assert.ok(isAbsolute(candidate) && isAbsolute(output), "Absolute candidate and fresh output paths required");
  assert.match(pin, /^[a-f0-9]{64}$/u);
  const { readSealedBimPagesCandidateV1 } = await import("./pages-install.ts");
  const { view } = await readSealedBimPagesCandidateV1(candidate, pin, signal);
  const read = async path => {
    signal?.throwIfAborted();
    const entry = view.entries.find(row => row.path === path);
    assert.ok(entry && entry.bytes <= limit, `Missing or oversized metadata: ${path}`);
    return view.readFile(path);
  };
  const text = (await read("release.json")).toString("utf8");
  assert.equal(text, release?.text, "Candidate release differs from verified release");
  const route = siteModuleRouteV1(JSON.parse(text));
  assert.equal(route, release?.route, "Candidate module route differs from verified route");
  const files = await Promise.all(names.map(async name => [name, await read(route.slice(1) + name)]));
  signal?.throwIfAborted();
  await mkdir(output);
  for (const [name, bytes] of files) {
    signal?.throwIfAborted();
    await writeFile(join(output, name), bytes, { flag: "wx" });
  }
  return output;
}
