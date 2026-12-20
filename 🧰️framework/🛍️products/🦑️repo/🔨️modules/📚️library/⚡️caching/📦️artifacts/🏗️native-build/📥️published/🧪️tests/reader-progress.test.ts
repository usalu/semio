import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import ts from "typescript";
import cases from "./reader-progress.json" with { type: "json" };

const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const file = ts.createSourceFile("published.ts", source, ts.ScriptTarget.Latest, true);
const reader = file.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "publishedExecutableDigestV1");
if (!reader) throw Error("Missing published executable reader");
const code = ts.transpileModule(reader.getText(file), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

test("the published reader yields on short reads and bounds progress emissions", async () => {
  using db = new Database(":memory:");
  const checkpointOracle = db.query(`with recursive checkpoints(read) as (
    select (?1 + ?2 - 1) / ?2 union all
    select read + (?1 + ?2 - 1) / ?2 from checkpoints where read + (?1 + ?2 - 1) / ?2 <= ?3
  ) select read from checkpoints`);

  for (const row of cases) {
    let reads = 0;
    const yielded: number[] = [];
    const reported: number[] = [];
    const elapsed: number[] = [];
    const handle = {
      async read() {
        if (reads >= row.reads) return { bytesRead: 0 };
        reads++;
        return { bytesRead: row.bytesPerRead };
      },
      async close() {},
    };
    const run = new Function("open", "createHash", "checkResourceLeaseControl", "performance", code + "\nreturn publishedExecutableDigestV1;")(
      async () => handle, createHash, () => {}, { now: () => reads * row.millisecondsPerRead },
    );
    await run("fixture", row.reads * row.bytesPerRead, {
      async publish(activity: { elapsedMs: number }) {
        reported.push(reads);
        elapsed.push(activity.elapsedMs);
      },
      async yieldContinuation() { yielded.push(reads); },
    });
    const checkpoints = checkpointOracle.all(4 * 1024 * 1024, row.bytesPerRead, row.reads) as { read: number }[];
    expect(yielded).toEqual(checkpoints.map(item => item.read));
    expect(yielded).toHaveLength(row.checkpoints);
    expect(reported).toEqual(row.progress);
    expect(elapsed).toEqual(row.progress.map(read => read * row.millisecondsPerRead));
  }
});
