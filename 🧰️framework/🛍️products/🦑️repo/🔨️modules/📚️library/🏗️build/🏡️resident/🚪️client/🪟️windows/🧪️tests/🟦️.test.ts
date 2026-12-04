import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {win32} from "node:path";
import cases from "./🔣️.json";

test("Windows endpoints match the node path and SHA-256 oracle", () => {
 for (const row of cases) {
  const root = row.canonicalRoot.startsWith("\\\\?\\UNC\\")
   ? "\\\\" + row.canonicalRoot.slice(8)
   : row.canonicalRoot.startsWith("\\\\?\\") ? row.canonicalRoot.slice(4) : row.canonicalRoot;
  const id = createHash("sha256").update("semio-repo-service-v1\0").update(root).digest("hex").slice(0, 12);
  expect(root, row.name).toBe(row.root);
  expect(id, row.name).toBe(row.worktree);
  expect("\\\\.\\pipe\\semio-repo--1-" + id, row.name).toBe(row.endpoint);
  expect(win32.join(row.profile, "semio", "repo", id, "key"), row.name).toBe(row.key);
 }
});
