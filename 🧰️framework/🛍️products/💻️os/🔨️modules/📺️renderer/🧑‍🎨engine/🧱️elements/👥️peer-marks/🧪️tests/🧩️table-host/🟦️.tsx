import React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { act } from "@testing-library/react";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { TableHost } from "../../../📊️Table/🟦️.tsx";
import { LocalDocumentOwnerContext } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { clearArtifactPresenceRosterV1, clearLocalPresenceActorV1, publishArtifactPresenceRosterV1, publishLocalPresenceActorV1 } from "../../../👕️canvas-presence/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const RUNTIME = "peer-marks-table-host";
const owner = { id: "owner", active: true, identity: { pluginId: "p", appId: "a", sessionInstanceId: 1, runtimeKey: RUNTIME, clientInstanceId: "c" }, subscribeRetirement: () => () => undefined };

afterEach(() => {
  cleanup();
  clearArtifactPresenceRosterV1(RUNTIME);
  clearLocalPresenceActorV1(RUNTIME);
});

const mount = () => render(
  <LocalDocumentOwnerContext.Provider value={owner as never}>
    <TableHost
      node={{ type: "componentScene", surfaceId: "pool", controllerId: "c", componentKind: "table", table: { columnsJson: JSON.stringify(fixture.columns), rowsJson: JSON.stringify(fixture.rows), domainId: fixture.domain, domainGranularityId: "object" } } as never}
      onAction={(() => undefined) as never}
    />
  </LocalDocumentOwnerContext.Provider>,
);
const row = (view: ReturnType<typeof mount>, id: string) => view.container.querySelector(`tbody tr[data-row-id="${id}"]`)!;

describe("a table window shows the marks of its peers", () => {
  it("marks the rows the peers select and hover, speaks them accessibly, and drops them when a peer leaves", () => {
    publishLocalPresenceActorV1(RUNTIME, fixture.me);
    const view = mount();
    expect(row(view, "beam-a").getAttribute("data-peer-marks")).toBeNull();
    act(() => publishArtifactPresenceRosterV1(RUNTIME, fixture.roster as never));
    expect(row(view, "beam-a").getAttribute("data-peer-marks")).toBe("selection:ada hover:bo");
    expect(row(view, "beam-a").getAttribute("aria-description")).toBe("Ada's selection, Bo's hover");
    expect(row(view, "beam-b").getAttribute("aria-description")).toBe("Ada's hover");
    expect(row(view, "beam-c").getAttribute("data-peer-marks")).toBeNull();
    expect((row(view, "beam-a") as HTMLElement).style.boxShadow).toContain("var(--presence-2)");
    expect([...row(view, "beam-a").querySelectorAll("[data-peer-badge]")].map((badge) => badge.textContent)).toEqual(["AD", "BO"]);
    act(() => publishArtifactPresenceRosterV1(RUNTIME, fixture.roster.filter((peer) => peer.actor !== "ada") as never));
    expect(row(view, "beam-a").getAttribute("aria-description")).toBe("Bo's hover");
    expect(row(view, "beam-b").getAttribute("data-peer-marks")).toBeNull();
  });

  it("shows no mark while the session has no admitted actor (no hub)", () => {
    const view = mount();
    act(() => publishArtifactPresenceRosterV1(RUNTIME, fixture.roster as never));
    expect(view.container.querySelectorAll("[data-peer-marks]").length).toBe(0);
  });
});
