import assert from "node:assert/strict";
import { test } from "node:test";
import { openPickedFileV1, type PickedFileRouteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import cases from "./picked-file-outcome-cases.json" with { type: "json" };

for (const fixture of cases) {
  test(fixture.id, async () => {
    const abort = new AbortController();
    const seen: string[] = [];
    const reports: string[] = [];
    const destroyed: number[] = [];
    let finished = 0;
    let released = 0;
    const failure = () => {
      if (fixture.abort) abort.abort(new Error("task was cancelled"));
      if (fixture.kind === "reason") return abort.signal.reason;
      if (fixture.kind === "browser-abort") return new DOMException("request stopped", "AbortError");
      return new Error("transport fault");
    };
    await openPickedFileV1({
      select: async () => ({ name: "test.pdf" }),
      claim: () => true,
      release: () => { released++; },
      track: () => ({ signal: abort.signal, finish: () => { finished++; }, cancel: () => abort.abort(), progress: () => {} }),
      route: async () => ({ kind: "routed", artifactRef: "pdf" }) as PickedFileRouteV1,
      resolveOwner: async () => "owner",
      importInto: async () => {
        if (fixture.during === "import") throw failure();
        return 12;
      },
      commit: async () => { throw failure(); },
      destroy: async (_, id) => {
        destroyed.push(id);
        if (fixture.destroyFails) throw new Error("close failed");
      },
      report: message => { reports.push(message); },
      notify: value => { seen.push(value.kind); },
    });
    assert.deepEqual(seen, [fixture.outcome]);
    assert.deepEqual(reports, fixture.report);
    assert.deepEqual(destroyed, fixture.destroyed);
    assert.deepEqual([finished, released], [1, 1]);
  });
}
