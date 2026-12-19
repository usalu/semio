/** 📲️ Presence across a phone, a tablet and a desktop: each device's roster entry is a view the others can follow, a touch is shared like a pointer and keeps its last position, and a cursor on an anchor beyond the screen is pinned to its edge — the vectors are shared JSON, `lodash`'s `clamp` the third-party oracle of the pinned positions.
 *
 * @see ../🧫️fixtures/📲️cross-device-presence/🔣️.json
 * @see ../../🔨️modules/👥️presence/🧪️tests/🔬️unit/🦀️.rs — the Rust twin admits the same roster states
 * @see ../../🎯️targets/⚛️react/🔨️modules/👥️presence/🟦️.tsx
 */

import { render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import clamp from "lodash/clamp";
import { describe, expect, it, vi } from "vitest";
import { presenceProblem, type PresenceState } from "@semio-tech/course";
import { CoursePresence, PresenceFooter, PresenceProvider, courseText, placePeers, presenceView, usePresencePointer } from "@semio-tech/course-react";
import vectors from "../🧫️fixtures/📲️cross-device-presence/🔣️.json";
import { box, snapshot } from "../🧰️presence-client-kit/🟦️.tsx";

describe("📲️ cross-device presence", () => {
  for (const observer of vectors.roster) {
    it(`lets the ${observer.device} follow every other device (${observer.roster} roster), each device's view admitted`, async () => {
      const phone = observer.viewport[0] < 768;
      vi.stubGlobal("matchMedia", (query: string) => ({ matches: query === "(max-width: 767px)" && phone, media: query, onchange: null, addEventListener: () => undefined, removeEventListener: () => undefined, addListener: () => undefined, removeListener: () => undefined, dispatchEvent: () => false }));
      try {
        const members = vectors.roster.map((entry, index) => ({ session: `s-${index}`, colour: index, state: entry.state as PresenceState }));
        for (const member of members) expect(presenceProblem(member.state)).toBeUndefined();
        const view = presenceView({ ...snapshot(members), tag: observer.state.tag }, courseText("en"));
        const followed: string[] = [];
        render(<PresenceProvider view={view} setTask={() => undefined}><PresenceFooter text={courseText("en")} locale="en" onFollow={(tag) => followed.push(tag)} onStop={() => undefined} /></PresenceProvider>);
        const others = vectors.roster.filter((entry) => entry.device !== observer.device).map((entry) => entry.state.tag).sort();
        const buttons = (): HTMLButtonElement[] => [...document.querySelectorAll<HTMLButtonElement>("[data-follow-user]")];
        expect(observer.roster).toBe(phone ? "popover" : "inline");
        if (!phone) {
          expect(buttons().map((button) => button.dataset.followUser).sort()).toEqual(others);
          for (const button of buttons()) { expect(button.disabled).toBe(false); button.click(); }
          expect(followed.sort()).toEqual(others);
          return;
        }
        expect(buttons()).toHaveLength(0);
        const user = userEvent.setup();
        const trigger = (): HTMLButtonElement => document.querySelector<HTMLButtonElement>("[data-presence-roster-trigger]")!;
        for (const tag of others) {
          await user.click(trigger());
          await waitFor(() => expect(document.querySelector("[data-presence-menu]")).not.toBeNull(), { timeout: 10_000 });
          expect(buttons().map((button) => button.dataset.followUser).sort()).toEqual(others);
          expect(buttons().every((button) => !button.disabled && button.classList.contains("course-cell"))).toBe(true);
          await user.click(buttons().find((button) => button.dataset.followUser === tag)!);
          await waitFor(() => expect(document.querySelector("[data-presence-menu]")).toBeNull());
        }
        expect(followed).toEqual(others);
        await user.click(trigger());
        await waitFor(() => expect(document.querySelector("[data-presence-menu]")).not.toBeNull(), { timeout: 10_000 });
        await user.keyboard("{Escape}");
        await waitFor(() => expect(document.querySelector("[data-presence-menu]")).toBeNull());
        await waitFor(() => expect(document.activeElement).toBe(trigger()));
      } finally {
        vi.unstubAllGlobals();
      }
    });
  }

  function Harness(props: { readonly presence: CoursePresence }) {
    usePresencePointer(props.presence);
    return <section data-presence-anchor="home:board"><button type="button">Board</button></section>;
  }

  for (const vector of vectors.touch) {
    it(`shares a touch like a pointer: ${vector.id}`, () => {
      const presence = { point: vi.fn(), focusOn: vi.fn(), drag: vi.fn() };
      render(<Harness presence={presence as unknown as CoursePresence} />);
      const anchor = document.querySelector<HTMLElement>('[data-presence-anchor="home:board"]')!;
      box(anchor, { left: 100, top: 80, width: 200, height: 40 });
      for (const step of vector.events) {
        const [clientX, clientY] = step.at as [number, number];
        if (step.type === "touchmove") {
          const event = new Event("touchmove", { bubbles: true });
          Object.assign(event, { touches: [{ clientX, clientY }] });
          anchor.dispatchEvent(event);
          continue;
        }
        const event = Object.assign(new MouseEvent(step.type, { bubbles: step.type !== "pointerleave", clientX, clientY, buttons: step.buttons }), { pointerType: step.pointerType });
        (step.type === "pointerleave" ? document.documentElement : anchor).dispatchEvent(event);
      }
      expect(presence.point.mock.calls.at(-1)?.[0] ?? null).toEqual(vector.last);
    });
  }

  const { edges } = vectors;
  function stage(lane = 0): { readonly layer: HTMLElement; readonly restore: () => void } {
    const [width, height] = edges.viewport as [number, number];
    const before = [window.innerWidth, window.innerHeight] as const;
    Object.defineProperties(window, { innerWidth: { configurable: true, value: width }, innerHeight: { configurable: true, value: height } });
    const bar = document.createElement("header");
    bar.dataset.courseBar = "";
    box(bar, { left: 0, top: 0, width, height: edges.navbarBottom });
    const footer = document.createElement("section");
    footer.dataset.presenceFooter = "";
    box(footer, { left: 0, top: edges.footerTop, width, height: height - edges.footerTop });
    const layer = document.createElement("div");
    const app = document.createElement("div");
    app.className = "course-app";
    if (lane > 0) { app.dataset.petsLane = ""; app.style.setProperty("--course-pets-lane", `${lane}rem`); }
    document.body.append(app, bar, footer, layer);
    return { layer, restore: () => { app.remove(); bar.remove(); footer.remove(); layer.remove(); Object.defineProperties(window, { innerWidth: { configurable: true, value: before[0] }, innerHeight: { configurable: true, value: before[1] } }); } };
  }
  function mark(layer: HTMLElement, x: number, y: number): HTMLElement {
    const element = document.createElement("div");
    element.dataset.peer = "cursor";
    element.dataset.anchor = edges.anchor;
    element.dataset.x = String(x);
    element.dataset.y = String(y);
    element.hidden = true;
    const label = document.createElement("span");
    label.className = "course-peer-label";
    Object.defineProperties(label, { offsetWidth: { value: edges.label[0] }, offsetHeight: { value: edges.label[1] } });
    element.append(label);
    layer.append(element);
    return element;
  }

  for (const vector of edges.cursors) {
    it(`pins a cursor beyond the screen to its edge: ${vector.id}`, () => {
      const { layer, restore } = stage((vector as { petsLaneRem?: number }).petsLaneRem);
      const anchor = document.createElement("div");
      try {
        anchor.dataset.presenceAnchor = edges.anchor;
        const [left, top, width, height] = vector.box as [number, number, number, number];
        box(anchor, { left, top, width, height });
        document.body.append(anchor);
        const peer = mark(layer, vector.at[0]!, vector.at[1]!);
        placePeers(layer);
        expect(peer.hidden).toBe(false);
        expect(peer.dataset.edge ?? null).toBe(vector.expected.edge);
        expect(peer.style.transform).toBe(`translate(${vector.expected.left}px, ${vector.expected.top}px)`);
        const aimed = [left + vector.at[0]! * width, top + vector.at[1]! * height] as const;
        const oracle = vector.expected.edge === null ? aimed : ([clamp(aimed[0], 0, edges.viewport[0]! - edges.label[0]!), clamp(aimed[1], edges.navbarBottom, edges.footerTop - ((vector as { petsLaneRem?: number }).petsLaneRem ?? 0) * 16 - edges.label[1]!)] as const);
        expect([vector.expected.left, vector.expected.top]).toEqual([...oracle]);
      } finally {
        anchor.remove();
        restore();
      }
    });
  }

  it("lines up the cursors whose anchor this device does not lay out along the bottom, named by their label", () => {
    const { layer, restore } = stage();
    try {
      const peers = Array.from({ length: edges.away.peers }, () => mark(layer, 0.5, 0.5));
      placePeers(layer);
      expect(peers.map((peer) => [peer.hidden, peer.dataset.edge, peer.style.transform])).toEqual(edges.away.expected.map((place) => [false, "away", `translate(${place.left}px, ${place.top}px)`]));
    } finally {
      restore();
    }
  });
});
