/** 🧪️ Provisional identity across World3d's context and shared hook. */
import * as React from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { ToolRunProvisionalIdsContext as Shared, useToolRunProvisional } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🟦️.tsx";
import { ToolRunProvisionalIdsContext as World } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏯️tool-run-trace/🟦️.tsx";
import cases from "./cases.json";
afterEach(cleanup);
it("tracks provisional membership and retirement through the World3d provider", () => {
  expect(World).toBe(Shared);
  function Probe({ id, interactionId }: { id: string; interactionId?: string }) {
    return <output>{String(useToolRunProvisional({ id, interactionId }))}</output>;
  }
  const first = cases[0]!;
  const view = render(<World.Provider value={new Set(first.ids)}><Probe id={first.id} interactionId={first.interactionId || undefined} /></World.Provider>);
  for (const row of cases) {
    view.rerender(<World.Provider value={new Set(row.ids)}><Probe id={row.id} interactionId={row.interactionId || undefined} /></World.Provider>);
    expect(view.getByRole("status").textContent).toBe(String(row.expected));
    expect(row.expected).toBe(row.ids.includes(row.id) || (!!row.interactionId && row.ids.includes(row.interactionId)));
  }
  view.rerender(<Probe id="a" />);
  expect(view.getByRole("status").textContent).toBe("false");
});
