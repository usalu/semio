import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import rows from "./native-triroot.json";
import { assertNativeTrirootV1 } from "./native-triroot.mjs";

test("physical roots agree with the authenticated caller and retained source", async () => {
  const generated = process.env.PDF_ACCEPTANCE_TEST_OUTPUT;
  if (!generated || !isAbsolute(generated) || await realpath(generated) !== generated) throw new Error("Physical acceptance test output required");
  const base = await mkdtemp(join(generated, "triroot-"));
  const db = new Database(":memory:");
  try {
    for (const name of ["workspace", "code", "source"]) await mkdir(join(base, name));
    for (const row of rows) {
      const path = (name: string) => join(base, name);
      const oracle = db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?1 = ?7 and ?8 = ?9 as accepted").get(row.workspace, row.requestedWorkspace, row.code, row.requestedCode, row.source, row.requestedSource, row.retainedWorkspace, row.digest, row.requestedDigest) as { accepted: number };
      let accepted = true;
      try { await assertNativeTrirootV1({ repositoryRoot: path(row.workspace), codeRoot: path(row.code) }, { workspace: path(row.retainedWorkspace), sourceRoot: path(row.source), sourceDigest: row.digest }, { workspace: path(row.requestedWorkspace), codeRoot: path(row.requestedCode), sourceRoot: path(row.requestedSource), sourceDigest: row.requestedDigest }); } catch { accepted = false; }
      expect(accepted, row.id).toBe(row.accepted);
      expect(accepted, row.id).toBe(Boolean(oracle.accepted));
    }
  } finally { db.close(); await rm(base, { recursive: true, force: true }); }
});
