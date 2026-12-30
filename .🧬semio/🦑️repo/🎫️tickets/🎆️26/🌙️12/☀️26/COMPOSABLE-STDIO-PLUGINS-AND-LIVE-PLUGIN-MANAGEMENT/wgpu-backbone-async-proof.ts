import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import ts from "typescript";
import rows from "./wgpu-backbone-async.cases.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const source = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🧲️contributions-and-backbone/🟦️.ts", workspace)).text();
const tree = ts.createSourceFile("backbone.ts", source, ts.ScriptTarget.Latest, true);
const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "createContributionsAndBackbone");
assert(fn, "actual document backbone factory");
const code = ts.transpile(fn.getText(tree).replace(/^export /u, "")) + "\nreturn createContributionsAndBackbone;";

using db = new Database(":memory:");
const oracle = db.query<{ state: string }, [number]>("select case when ? then 'rejected' else 'settled' end as state");
for (const row of rows) {
  const events: string[] = [];
  let started = 0;
  let observed = 0;
  class Drive {
    async observe() {
      const turn = ++started;
      await new Promise(resolve => setTimeout(resolve, 5));
      if (row.rejectSecond && turn === 2) throw Error("download refused");
      observed = turn;
      events.push("observed-" + turn);
    }
    owesASettle() { return observed === 1; }
    takeAcknowledgements() { return []; }
    progressed() { return true; }
    hostEffects() { events.push("effects"); return []; }
    report() {}
  }
  const ports = {
    serializeWgpuActorCall: async (_id: number, run: () => Promise<unknown>) => run(),
    WgpuTypedOperationDrive: Drive,
    WGPU_TYPED_OPERATION_SETTLE_LIMIT: 2,
    submitTurn: async () => { events.push("submit"); return {}; },
    yieldWgpuUi: async () => {},
    decodeAppFrame: () => ({}),
  };
  const make = new Function(...Object.keys(ports), code)(...Object.values(ports));
  const owner = make({
    requireActorId: () => 1,
    requireUiRoute: () => ({ accept: async () => [] }),
    executeFor: () => undefined,
    drainSpawnedJobs: async () => ({ frames: [] }),
    emptyInvocation: () => undefined,
  });
  const result = await owner.receiveDocumentBackbone(1, "doc", new Uint8Array()).then(
    () => "settled",
    (error: Error) => { assert.equal(error.message, "download refused"); return "rejected"; },
  );
  assert.equal(result, oracle.get(Number(row.rejectSecond))?.state);
  assert.deepEqual(events, row.events);
}
console.log("Document backbone waits for both asynchronous observations and propagates settlement failure");
