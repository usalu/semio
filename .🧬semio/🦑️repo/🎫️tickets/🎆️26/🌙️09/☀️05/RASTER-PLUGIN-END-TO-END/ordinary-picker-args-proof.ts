import assert from "node:assert/strict";
import { resolve } from "node:path";
import cases from "./ordinary-picker-args.fixture.json";

const source = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts");
const { importOpenedFilesV1 } = await import(source);

for (const row of cases) {
  const contents = row.payloadSymbol.repeat(row.contentLength);
  const controller = new AbortController();
  const chunks: string[] = [];
  const delivered: number[] = [];
  let aborts = 0;
  let dispatching = false;
  const retainedArgs = Object.freeze({ fileSelectionNonce: row.nonce, name: "untrusted", payload: "untrusted", chunk: -1, chunkCount: -1 });
  const result = await importOpenedFilesV1({ actions: [{ id: "importAbort" }] }, [{ name: row.file, contents }], "importPngFile", false,
    async (action: string, args: Record<string, unknown>) => {
      assert(!dispatching, "Chunk dispatch overlapped");
      if (action === "importAbort") {
        assert.deepEqual(args, {});
        aborts++;
        return;
      }
      dispatching = true;
      assert.equal(action, "importPngFile");
      assert.equal(args.fileSelectionNonce, row.nonce);
      assert.equal(args.name, row.file);
      assert.equal(args.chunk, chunks.length);
      assert.equal(args.chunkCount, row.chunkLengths.length);
      assert.equal(typeof args.payload, "string");
      assert.equal((args.payload as string).length, row.chunkLengths[chunks.length]);
      chunks.push(args.payload as string);
      await Bun.sleep(0);
      if ("abortAfter" in row && chunks.length === row.abortAfter) controller.abort();
      dispatching = false;
    },
    controller.signal, (completed:number, total:number) => {
      assert.equal(total, row.chunkLengths.length);
      delivered.push(completed);
    }, retainedArgs);
  const aborted = "abortAfter" in row;
  assert.equal(result, aborted ? "cancelled" : "done", row.name);
  assert.equal(aborts, aborted ? 1 : 0, row.name);
  assert.deepEqual(delivered, chunks.map((_chunk, index) => index + 1), row.name);
  assert.equal(chunks.length, aborted ? row.abortAfter : row.chunkLengths.length, row.name);
  const prefixLength = row.chunkLengths.slice(0, chunks.length).reduce((total, length) => total + length, 0);
  assert.equal(chunks.join(""), contents.slice(0, prefixLength), row.name);
}
console.log("Ordinary chooser forwards unchanged correlation on authorized chunks, preserves canonical page arguments and stops on Cancel (" + cases.length + " cases).");
