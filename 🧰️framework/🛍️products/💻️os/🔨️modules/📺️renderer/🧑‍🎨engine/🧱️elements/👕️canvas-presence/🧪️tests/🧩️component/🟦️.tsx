import { afterEach, describe, expect, it } from "vitest";
import { createElement } from "react";
import { act } from "@testing-library/react";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { CanvasPresenceOverlayV1 } from "../../🟦️.tsx";
import { clearArtifactPresenceRosterV1, publishArtifactPresenceRosterV1 } from "../../🟦️.ts";
import fixture from "../../../👥️peer-marks/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };

const RUNTIME = "canvas-presence-domain-wide";
afterEach(() => {
  cleanup();
  clearArtifactPresenceRosterV1(RUNTIME);
});

const mount = (locale: "en" | "de", domainWideMarks: boolean) => render(
  createElement(CanvasPresenceOverlayV1, { runtimeKey: RUNTIME, windowId: "grid", space: "world", myActor: fixture.me, locale, domain: fixture.domain, domainWideMarks, localSizePx: [800, 600] }),
);
const roster = fixture.roster.map((peer) => ({ ...peer, views: [] }));

describe("the Grid overlay marks what peers select, whatever window they view", () => {
  for (const locale of ["en", "de"] as const) {
    it(`paints one named chip per peer mark for targets without a world position (${locale})`, () => {
      const view = mount(locale, true);
      act(() => publishArtifactPresenceRosterV1(RUNTIME, roster as never));
      const chips = [...view.container.querySelectorAll("[data-peer-marks]")].map((chip) => [chip.getAttribute("data-peer-mark"), chip.getAttribute("data-peer-actor"), chip.getAttribute("aria-label")]);
      const expected = Object.values(fixture.expected[locale]).flat().map(([kind, actor, label]) => [kind, actor, label]);
      expect(chips.sort()).toEqual(expected.sort());
      act(() => publishArtifactPresenceRosterV1(RUNTIME, roster.filter((peer) => peer.actor === fixture.me) as never));
      expect(view.container.querySelectorAll("[data-peer-marks]").length).toBe(0);
    });
  }
});
