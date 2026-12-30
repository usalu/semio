import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

test("refused replay proof cancels and acknowledges without publishing indices", async () => {
  const pattern = "*framework/*modules/*app-channel/*replay-coverage/client.ts";
  const paths = Array.from(new Bun.Glob(pattern).scanSync("."));
  expect(paths).toHaveLength(1);
  const { ReplayCoverageClient } = await import(process.cwd() + "/" + paths[0]);
  const db = new Database(":memory:");
  db.run("CREATE TABLE calls (position INTEGER PRIMARY KEY, kind TEXT NOT NULL)");
  let sequence = 0;
  const scope = { operation: 1n, generation: 7n };
  const ledger = {
    nextSeq: () => ++sequence,
    send: async ({ ReplayCoverage: { seq, action } }: any) => {
      db.run("INSERT INTO calls(kind) VALUES (?)", [action.kind]);
      if (action.kind === "poll") throw new Error("UnsupportedOwner");
      const reply = action.kind === "append"
        ? { kind: "append", ...scope, acceptedBytes: action.chunk.length }
        : { kind: action.kind, ...scope };
      return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
    },
  };
  await expect(new ReplayCoverageClient(ledger, 1, "flow").read("doc", 5, [new Uint8Array([9])])).rejects.toThrow("UnsupportedOwner");
  const calls = db.query("SELECT kind FROM calls ORDER BY position").all().map((row: any) => row.kind);
  expect(calls).toEqual(["begin", "append", "seal", "poll", "cancel", "acknowledge"]);
  expect(db.query("SELECT count(*) AS n FROM calls WHERE kind = 'read'").get()).toEqual({ n: 0 });
  db.close();
});
