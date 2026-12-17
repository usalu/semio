import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setImmediate } from "node:timers";
import {canonicalGoPlan, observeCanonicalGoPlanV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const layout = {
  testsDirectory: "tests", implementationFilename: "file.go", packagesDirectory: "packages", languageDirectory: "go",
  opaqueDirectoryNames: ["fixtures", "oracles", "packages"], sourceDirectoryNames: ["member"],
};

test("ordinary Go module observation yields and honours its live cancellation", async () => {
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("Issued test artifacts required");
  const root = mkdtempSync(join(realpathSync(artifacts), "go-plan-"));
  try {
    writeFileSync(join(root, "go.mod"), "module example.test/observation\n");
    writeFileSync(join(root, "file.go"), "package observation\n");
    using oracle = new Database(":memory:");
    const directories = oracle.query("WITH RECURSIVE seq(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM seq WHERE i < ?1) SELECT 'leaf-' || i AS name FROM seq").all(fixture.ordinaryDirectories) as {name:string}[];
    expect(directories.length).toBe(fixture.ordinaryDirectories);
    for (const {name} of directories) mkdirSync(join(root, name));
    const signal = new AbortController().signal;
    const observed = await observeCanonicalGoPlanV1(root,signal,layout);
    expect(observed.packages).toEqual(fixture.packages);
    expect(observed).toEqual(canonicalGoPlan(root,layout));
    const stopped = new AbortController(), reason = Error(fixture.expectedCancellation);
    const timer = setImmediate(() => stopped.abort(reason));
    try { await expect(observeCanonicalGoPlanV1(root,stopped.signal,layout)).rejects.toBe(reason); }
    finally { clearImmediate(timer); }
    let remaining = 100;
    const lease = {signal,remainingMilliseconds:()=>remaining,publish:()=>{},yieldContinuation:async()=>{}};
    const deadline = setImmediate(() => { remaining = 0; });
    try { await expect(observeCanonicalGoPlanV1(root,lease,layout)).rejects.toThrow("Original compiler admission deadline exhausted"); }
    finally { clearImmediate(deadline); }
  } finally { rmSync(root,{recursive:true,force:true}); }
});
