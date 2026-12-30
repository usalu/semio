import { expect, it } from "vitest";
import { applyProgramUtilitiesV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🟦️.ts";
import paneRequests from "./pane-requests.json";

it("applies the first request after a known empty detached snapshot and ignores foreign panes", () => {
  const app = { windowKinds: [{ id: "canvas", utilities: ["pane.brush", "pane.transform"] }], utilities: [{ id: "pane.brush" }, { id: "pane.transform" }] };
  const caches = { primary: new Map<string, { hash: string; value: unknown }>(), detached: new Map<string, { hash: string; value: unknown }>() };
  const active = new Map<string, string>();
  paneRequests.events.forEach(({ scope, snapshot, active: expected }, index) => {
    const owner = scope as keyof typeof caches;
    const id = paneRequests[owner];
    const cache = caches[owner];
    if (snapshot !== null) cache.set("engagements", { hash: String(index), value: snapshot });
    applyProgramUtilitiesV1(cache, app as never, [{ id, windowKindId: "canvas" }], null, (window, choice) => {
      if (choice === null) active.delete(window);
      else active.set(window, choice);
    });
    expect(Object.fromEntries(active)).toEqual(expected);
  });
});
