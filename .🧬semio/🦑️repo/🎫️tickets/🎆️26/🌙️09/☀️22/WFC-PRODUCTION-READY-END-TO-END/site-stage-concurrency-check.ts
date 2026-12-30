import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { constants } from "node:fs";
import { copyFile, lstat, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import { listBuildOutputV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import cases from "./site-stage-concurrency-cases.json" with { type: "json" };
const output = resolve(import.meta.dir, "🗑️generated"), db = new Database(":memory:");
try {
  for (const row of cases) {
    const root = await mkdtemp(join(output, "site-race-")), build = join(root, "build"); await mkdir(build);
    try {
      await writeFile(join(build, "a.js"), "old-a"); await writeFile(join(build, "index.html"), "old-index");
      let copies = 0;
      const copying = async (from: string, to: string, flags: number) => {
        await copyFile(from, to, flags);
        if (++copies !== 1) return;
        if (["copied", "both"].includes(row.change)) await writeFile(join(build, "a.js"), "new-a");
        if (["future", "both"].includes(row.change)) await writeFile(join(build, "index.html"), "new-index");
        if (row.change === "add") await writeFile(join(build, "new.js"), "new");
        if (row.change === "remove") await rm(join(build, "index.html"));
      };
      const { stageBuild } = await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts", import.meta.url), ["stageBuild"], { copyFile: copying, lstat, listBuildOutputV1, assertStaticSitePathsV1: () => {}, constants, mkdir, mkdtemp, rm, dirname, join });
      const before = [["a.js", "old-a"], ["index.html", "old-index"]];
      let after: string[][] = []; for (const name of await readdir(build)) after.push([name, await readFile(join(build, name), "utf8")]);
      let accepted = false; const progress: unknown[] = [];
      try {
        const stage = await stageBuild(build, undefined, (path: string, done: number, total: number) => progress.push([path, done, total])); accepted = true;
        assert.deepEqual([await readFile(join(stage, "a.js"), "utf8"), await readFile(join(stage, "index.html"), "utf8")], ["old-a", "old-index"]);
      } catch (error) { if (row.expected) throw error; }
      after = []; for (const name of await readdir(build)) after.push([name, await readFile(join(build, name), "utf8")]);
      const oracle = db.query("select (not exists(select value from json_each(?1) except select value from json_each(?2)) and not exists(select value from json_each(?2) except select value from json_each(?1))) ok").get(JSON.stringify(before), JSON.stringify(after)) as { ok: number };
      assert.equal(Boolean(oracle.ok), row.expected, row.id); assert.equal(accepted, row.expected, row.id);
      if (accepted) assert.deepEqual(progress, [["a.js", 1, 2], ["index.html", 2, 2]], row.id + " reports copy progress");
      if (!accepted) assert.equal((await readdir(root)).some(name => name.startsWith(".semio-site-")), false, row.id + " cleans staging");
    } finally { await rm(root, { recursive: true, force: true }); }
  }
  console.log(JSON.stringify({ cases: cases.length, sqlite: true, result: "staging-churn-refused" }));
} finally { db.close(); }
