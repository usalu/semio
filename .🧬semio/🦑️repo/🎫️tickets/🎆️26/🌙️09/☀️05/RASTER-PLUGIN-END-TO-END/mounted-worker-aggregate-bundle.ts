import assert from "node:assert/strict";
import { join } from "node:path";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/";
export const unitsPath = base + "🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs";
export const turnPath = base + "🔄️turn/🌀️poll-kernel-turn/🦀️.rs";
export const sha = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
const expected = new Map([
  [unitsPath,"d94b3bf9c727c4c5e005cca4c3e75565c16475406844c22e714ca6861cecaea3"],
  [turnPath,"e4912e80e24dd0a897d933c4d1d72d01c0bfe597119ebc40d73c7a232380622f"],
]);

export async function buildAggregate() {
  const patch = await Bun.file(join(import.meta.dir, "mounted-worker-aggregate-proposal.patch")).text();
  const lines = patch.trimEnd().split("\n");
  const files = new Map<string,{ original: string, candidate: string }>();
  for (let cursor = 0; cursor < lines.length;) {
    const source = lines[cursor++];
    const target = lines[cursor++];
    assert(source.startsWith("--- ") && target.startsWith("+++ b/"), "Malformed source/target pair");
    const path = target.slice(6);
    assert(path.startsWith("🧰️framework/") && !files.has(path), "Unexpected or duplicate patch destination");
    const fresh = source === "--- /dev/null";
    assert(fresh || source === "--- a/" + path, "Patch rename is disallowed");
    assert(!fresh || !(await Bun.file(path).exists()), "Candidate file already exists");
    const original = fresh ? "" : await Bun.file(path).text();
    const expectedHash = expected.get(path);
    if (expectedHash) assert.equal(sha(original), expectedHash, "Reactor source changed " + path);
    let candidate = original;
    let hunks = 0;
    while (cursor < lines.length && lines[cursor].startsWith("@@ ")) {
      const header = lines[cursor++].match(/^@@ -\d+(?:,(\d+))? \+\d+(?:,(\d+))? @@/);
      assert(header, "Malformed patch hunk");
      const old: string[] = [], proposed: string[] = [];
      while (cursor < lines.length && !lines[cursor].startsWith("@@ ") && !lines[cursor].startsWith("--- ")) {
        const entry = lines[cursor++];
        const operation = entry[0];
        assert(operation === "+" || operation === "-" || operation === " ", "Malformed patch body " + path);
        if (operation !== "+") old.push(entry.slice(1));
        if (operation !== "-") proposed.push(entry.slice(1));
      }
      assert.equal(old.length, Number(header[1] ?? 1), "Original line count");
      assert.equal(proposed.length, Number(header[2] ?? 1), "Candidate line count");
      const before = old.join("\n") + "\n";
      const after = proposed.join("\n") + "\n";
      if (fresh) {
        assert.equal(hunks, 0, "New fixture must be a single hunk");
        assert.equal(old.length, 0);
        candidate = after;
      } else {
        assert.equal(candidate.split(before).length, 2, "Changed patch context " + path);
        candidate = candidate.replace(before, () => after);
      }
      hunks++;
    }
    assert(hunks > 0, "Missing patch hunks");
    files.set(path, { original, candidate });
  }
  assert.equal(files.size, 7, "Patch file count");
  for (const path of expected.keys()) assert(files.has(path), "Missing reactor candidate");
  return files;
}

if (import.meta.main) {
  for (const [path, {original, candidate}] of await buildAggregate()) {
    console.log(JSON.stringify({path, source: sha(original), candidate: sha(candidate)}));
  }
}
