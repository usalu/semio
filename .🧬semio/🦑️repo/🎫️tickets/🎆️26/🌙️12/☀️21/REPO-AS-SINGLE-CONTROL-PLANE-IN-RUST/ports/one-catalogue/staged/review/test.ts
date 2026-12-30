import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as {
  files: Record<string, string>;
  cases: { name: string; changes: { folder?: string; delete?: string; move?: [string, string]; write?: [string, string] }[]; bulk: boolean; list: string[]; confirm: boolean }[];
};
const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const below = (path: string) => Object.keys(fixture.files).filter(file => file.startsWith(path + "/"));

test("the shared review cases, judged independently", () => {
  for (const item of fixture.cases) {
    const rows = item.changes.flatMap(change => {
      if (change.folder) return below(change.folder).length || change.folder in fixture.files ? [] : [{ path: change.folder, line: `create ${change.folder}` }];
      if (change.write) return digest(fixture.files[change.write[0]] ?? "") === digest(change.write[1]) ? [] : [{ path: change.write[0], line: `rewrite ${change.write[0]}` }];
      const from = change.delete ?? change.move![0];
      const files = below(from).length ? below(from) : [from];
      return files.map(path => ({ path, line: change.delete ? `delete ${path}` : `move ${path} → ${change.move![1]}${path.slice(from.length)}` }));
    }).sort((left, right) => (left.path < right.path ? -1 : 1));
    expect(rows.map(row => row.line), item.name).toEqual(item.list);
    const folder = item.changes.some(change => !change.write && !change.folder && below(change.delete ?? change.move![0]).length > 0);
    expect(folder || (item.bulk && rows.length > 1), item.name).toBe(item.confirm);
  }
});
