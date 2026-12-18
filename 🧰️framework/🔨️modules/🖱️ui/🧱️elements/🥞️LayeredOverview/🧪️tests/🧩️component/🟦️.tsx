// #region 🔌️Adapters
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { centeredLastRowCells, followFactor, layeredZoomArm, layeredZoomMove, layeredZoomOut, layeredZoomOver, LAYERED_ZOOM_MUCH_PX, LAYERED_ZOOM_MOVE_PX, veilClip, veilClipPath, type LayeredCell } from "../../../../🔨️modules/🥞️layered-overview-geometry/🟦️.ts";
import { OverviewCard, OverviewCardAction } from "../../../🃏️OverviewCard/🟦️.tsx";
import { LayeredOverview } from "../../🟦️.tsx";
import { flatten } from "../../🔼️pan-promotion/🟦️.ts";
import { capturePosterFromCanvases } from "../../🧰️pane-helpers/🟦️.ts";
import { type LayeredCardState, type LayeredOverviewProps, type LayeredPane } from "../../📋️types/🟦️.ts";
import chunk from "lodash/chunk";
import swipeVectors from "../🧫️fixtures/👀️controlled-swipe/🔣️.json";
import { DatabaseSync } from "node:sqlite";
import modeVectors from "../🧫️fixtures/🔄️card-continuity/🔣️.json";
// #endregion 🔌️Adapters

// #region 🥞️LayeredOverviewBehaviour
const HOME = ["learner", "physics", "intro", "heating", "board", "cooling", "badges", "demand", "prefs"] as const;
const LABEL = (id: string): string => id.charAt(0).toUpperCase() + id.slice(1);
const GRID: Readonly<Record<string, LayeredCell>> = Object.fromEntries(HOME.map((id, index) => [id, { column: index % 3, row: Math.floor(index / 3) }]));
const LABELS: LayeredOverviewProps["labels"] = { grid: "Quizzes", overview: "Overview", waiting: (pane) => `${pane.label} is waiting to start`, failed: (pane) => `${pane.label} could not be loaded.`, neighbour: (pane, direction) => `Go ${direction} to ${pane.label}` };
const LATER = { warmStartMs: 1e9, warmIntervalMs: 1e9 } as const;

/** 🥞️ Pages that record when they are rendered. */
function pages(ids: readonly string[], rendered: string[] = [], extra: Partial<Record<string, Partial<LayeredPane>>> = {}): readonly LayeredPane[] {
  return ids.map((id) => ({ id, label: LABEL(id), icon: "award", render: ({ opened }) => (rendered.push(id), <div data-page={id}>{`${LABEL(id)} page${opened ? " (open)" : ""}`}</div>), ...extra[id] }));
}

/** 🃏️ A quiz-like card: a region named by a heading link, with a real Open button. */
function zoomControl(card: HTMLElement): HTMLElement {
  const control = card.querySelector<HTMLElement>("[data-layered-zoom]");
  if (control === null) throw new Error("missing explore control");
  return control;
}

function hoverZoom(card: HTMLElement, init: { readonly pointerType?: string } = {}): void {
  fireEvent.pointerOver(zoomControl(card), { pointerType: "mouse", ...init });
}

function pressZoom(card: HTMLElement): void {
  fireEvent.pointerDown(zoomControl(card), { pointerType: "mouse", button: 0 });
}

function releaseZoom(card: HTMLElement): void {
  fireEvent.pointerUp(zoomControl(card), { pointerType: "mouse", button: 0 });
}

function leaveZoom(card: HTMLElement, init: { readonly pointerType?: string } = {}): void {
  fireEvent.pointerOut(zoomControl(card), { pointerType: "mouse", relatedTarget: document.body, ...init });
}

function card(pane: LayeredPane, state: LayeredCardState): React.ReactNode {
  return (
    <OverviewCard as="section" slot="test-card" headingId={`card-${pane.id}`} icon={null} title={<a href={`#${pane.id}`}>{pane.label}</a>} className="pointer-events-auto" footerRight={<OverviewCardAction primary onClick={state.open}>{`Open ${pane.label}`}</OverviewCardAction>}>
      <p>{state.revealed ? "revealed" : "resting"}</p>
    </OverviewCard>
  );
}

function renderHome(props: Partial<LayeredOverviewProps> = {}, rendered: string[] = []) {
  const result = render(<LayeredOverview panes={pages(HOME, rendered)} cells={GRID} renderCard={card} labels={LABELS} lifecycle={LATER} {...props} />);
  const root = result.container.querySelector<HTMLElement>("[data-layered-overview]")!;
  return { ...result, root, strip: () => root.querySelector<HTMLElement>("[data-layered-strip]")!, veil: () => root.querySelector<HTMLElement>("[data-layered-veil]"), cardOf: (id: string) => root.querySelector<HTMLElement>(`[data-layered-card="${id}"] section`)! };
}

const fakeClock = () => vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "requestAnimationFrame", "cancelAnimationFrame", "performance", "Date"] });
const pane = (root: HTMLElement, id: string) => root.querySelector<HTMLElement>(`[data-layered-pane="${id}"]`)!;
const openedPane = () => document.querySelector<HTMLElement>("[data-layered-pane][data-opened]");
const frames = (ms: number) => {
  for (let spent = 0; spent < ms; spent += 10) act(() => void vi.advanceTimersByTime(Math.min(10, ms - spent)));
};
const numbers = (text: string) => (text.match(/-?\d+(?:\.\d+)?/gu) ?? []).map(Number);
const offsetOf = (transform: string, columns: number, rows: number) => {
  const [x = 0, y = 0] = numbers(transform.replace(/^translate3d|^translate/u, ""));
  return { x: (-x * columns) / 100, y: (-y * rows) / 100 };
};
const sized = (root: HTMLElement) => vi.spyOn(root, "getBoundingClientRect").mockReturnValue({ left: 0, top: 0, width: 900, height: 900, right: 900, bottom: 900, x: 0, y: 0, toJSON: () => ({}) });
const moveMouse = (clientX: number, clientY: number, pointerType: string = "mouse") => act(() => void window.dispatchEvent(new PointerEvent("pointermove", { clientX, clientY, pointerType })));

beforeEach(() => window.history.replaceState(null, "", "/"));
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  window.history.replaceState(null, "", "/");
});

describe("LayeredOverview", () => {
  it("keeps logical camera identity through responsive mode and cell changes", () => {
    const sql = new DatabaseSync(":memory:");
    try {
      for (const vector of modeVectors.cameraCases) {
        const mode = (value: string) => { if (value === "strip" || value === "swipe") return value; throw Error("Declared layout mode required"); };
        const renderer: LayeredOverviewProps["renderCard"] = (pane, state) => <>{card(pane, state)}{pane.id === "learner" ? <div data-layered-overview=""><a href="#nested">Nested owner</a></div> : null}</>;
        const props = { panes: pages(HOME), cells: GRID, renderCard: renderer, labels: LABELS, lifecycle: LATER, routing: "none" as const, reducedMotion: "always" as const, revealedId: null };
        const firstMode = mode(vector.before);
        const result = render(<LayeredOverview {...props} mode={firstMode} swipeId={firstMode === "swipe" ? "prefs" : undefined} camera={firstMode === "strip" ? { x: 1, y: 1 } : undefined} />);
        result.rerender(<LayeredOverview {...props} mode={firstMode} />);
        const root = result.container.querySelector<HTMLElement>("[data-layered-overview]")!;
        const link = within(result.container).getByRole("link", { name: "Learner" });
        const outside = document.createElement("button");
        document.body.append(outside);
        try {
        if (vector.focus === "owned") act(() => link.focus());
        if (vector.focus === "outside") act(() => outside.focus());
        if (vector.focus === "nested") act(() => within(result.container).getByRole("link", { name: "Nested owner" }).focus());
        const focused = document.activeElement;
        const cells = Object.fromEntries(vector.order.map((id, index) => [id, { column: index % 3, row: Math.floor(index / 3) }]));
        result.rerender(<LayeredOverview {...props} panes={pages(vector.order)} cells={cells} mode={mode(vector.after)} swipeId={vector.swipe ?? undefined} />);
        const oracle = sql.prepare("SELECT CAST(key AS INTEGER)%3 AS x, CAST(CAST(key AS INTEGER)/3 AS INTEGER) AS y FROM json_each(?) WHERE value=?").get(JSON.stringify(vector.order), vector.expected) as { x: number; y: number };
        const strip = root.querySelector<HTMLElement>("[data-layered-strip]")!;
        const actual = offsetOf(strip.style.transform, 3, Math.ceil(vector.order.length / 3));
        expect(actual.x, vector.id).toBeCloseTo(oracle.x);
        expect(actual.y, vector.id).toBeCloseTo(oracle.y);
        expect(root.dataset.layeredResting, vector.id).toBe(vector.expected);
        expect(document.activeElement, vector.id).toBe(focused);
        if (vector.focus === "owned") expect(link.isConnected, vector.id).toBe(true);
        } finally { result.unmount(); outside.remove(); }
      }
    } finally { sql.close(); }
  });

  it("makes the strip-mode overlay a scroll area and the swipe-mode card layer none", () => {
    const props = { panes: pages(HOME), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, routing: "none" as const };
    const result = render(<LayeredOverview {...props} mode="strip" />);
    const overlay = result.container.querySelector("[data-layered-overlay]")!;
    expect(overlay.getAttribute("data-slot")).toBe("scroll-area");
    expect(overlay.className).toContain("overflow-y-auto");
    expect(overlay.className).toContain("[scroll-padding-top:var(--window-content-dead-line)]");
    result.rerender(<LayeredOverview {...props} mode="swipe" />);
    expect(result.container.querySelector("[data-layered-overlay]")).toBe(overlay);
    expect(overlay.hasAttribute("data-slot")).toBe(false);
  });

  it("retains each focused card and its overlay through layout mode transitions", () => {
    for (const vector of modeVectors.cases) {
      const props = { panes: pages(HOME), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, routing: "none" as const };
      const mode = (value: string) => value === "strip" ? "strip" as const : "swipe" as const;
      const result = render(<LayeredOverview {...props} mode={mode(vector.modes[0]!)} />);
      const overlay = result.container.querySelector("[data-layered-overlay]");
      const link = within(result.container).getByRole("link", { name: "Learner" });
      act(() => link.focus());
      for (const next of vector.modes.slice(1)) {
        result.rerender(<LayeredOverview {...props} mode={mode(next)} />);
        expect(result.container.querySelector("[data-layered-overlay]"), vector.id).toBe(overlay);
        expect(within(result.container).getByRole("link", { name: "Learner" }), vector.id).toBe(link);
        expect(link.isConnected, vector.id).toBe(true);
        expect(document.activeElement, vector.id).toBe(link);
      }
      result.unmount();
    }
  });
  it("holds a fresh explore hover until the pointer moves off it, and releases a long move at once", () => {
    const armed = layeredZoomArm(10, 20);
    expect(layeredZoomOver(armed)).toEqual({ hold: armed, reveal: false });
    expect(layeredZoomOver(null)).toEqual({ hold: null, reveal: true });
    const drifted = layeredZoomMove(armed, 10 + LAYERED_ZOOM_MOVE_PX, 20, true);
    expect(drifted).toEqual({ hold: { ...armed, drifted: true }, reveal: false });
    expect(layeredZoomOut(drifted.hold)).toEqual({ hold: null, conceal: false });
    expect(layeredZoomMove(armed, 10 + LAYERED_ZOOM_MOVE_PX - 1, 20, true)).toEqual({ hold: armed, reveal: false });
    expect(layeredZoomMove(armed, 10 + LAYERED_ZOOM_MUCH_PX, 20, true)).toEqual({ hold: null, reveal: true });
    expect(layeredZoomMove(armed, 10 + LAYERED_ZOOM_MUCH_PX, 20, false)).toEqual({ hold: null, reveal: false });
    expect(layeredZoomOut(null)).toEqual({ hold: null, conceal: true });
    expect(layeredZoomOut(armed)).toEqual({ hold: armed, conceal: false });
  });

  it("paints a controlled camera and reveal in an inactive observation without emitting input", () => {
    const camera = vi.fn();
    const revealed = vi.fn();
    const props = { panes: pages(HOME), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, interactive: false, routing: "none" as const, reducedMotion: "always" as const, onCameraChange: camera, onRevealedIdChange: revealed };
    const result = render(<LayeredOverview {...props} camera={{ x: 1, y: 1 }} revealedId={null} />);
    const root = result.container.querySelector<HTMLElement>("[data-layered-overview]")!;
    const transform = () => root.querySelector<HTMLElement>("[data-layered-strip]")!.style.transform;
    expect(offsetOf(transform(), 3, 3).x).toBeCloseTo(2);
    expect(offsetOf(transform(), 3, 3).y).toBeCloseTo(2);
    result.rerender(<LayeredOverview {...props} camera={{ x: 1, y: 1 }} revealedId="board" revealedBy="focus" />);
    expect(root.querySelector<HTMLElement>('[data-layered-card="board"]')!.hasAttribute("data-revealed")).toBe(true);
    expect(offsetOf(transform(), 3, 3).x).toBeCloseTo(1);
    expect(offsetOf(transform(), 3, 3).y).toBeCloseTo(1);
    expect(root.querySelector<HTMLElement>('[data-layered-card="board"]')!.dataset.reveal).toBe("focus");
    result.rerender(<LayeredOverview {...props} camera={{ x: 0, y: 0 }} revealedId={null} />);
    expect(root.querySelector<HTMLElement>('[data-layered-card="board"]')!.hasAttribute("data-revealed")).toBe(false);
    expect(offsetOf(transform(), 3, 3).x).toBeCloseTo(0);
    expect(offsetOf(transform(), 3, 3).y).toBeCloseTo(0);
    expect(camera).not.toHaveBeenCalled();
    expect(revealed).not.toHaveBeenCalled();
  });

  it("reports bounded normalized camera input and leaves a controlled reveal to its owner", () => {
    const camera = vi.fn();
    const revealed = vi.fn();
    const { root, cardOf } = renderHome({ camera: { x: 0, y: 0 }, revealedId: null, onCameraChange: camera, onRevealedIdChange: revealed });
    sized(root);
    moveMouse(1800, -90);
    expect(camera).toHaveBeenLastCalledWith({ x: 1, y: 0 });
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    expect(revealed).toHaveBeenLastCalledWith("board", "pointer");
    expect(cardOf("board").closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
  });

  it("clears a hover reveal when an overview becomes an inactive preview", () => {
    const props = { panes: pages(HOME), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, reducedMotion: "always" as const };
    const result = render(<LayeredOverview {...props} />);
    const host = result.container.querySelector<HTMLElement>('[data-layered-card="board"]')!;
    hoverZoom(host, { pointerType: "mouse" });
    expect(host.hasAttribute("data-revealed")).toBe(true);
    result.rerender(<LayeredOverview {...props} interactive={false} />);
    expect(host.hasAttribute("data-revealed")).toBe(false);
    expect(result.container.querySelector<HTMLElement>("[data-layered-veil]")!.dataset.veil).toBe("whole");
    result.rerender(<LayeredOverview {...props} />);
    expect(host.hasAttribute("data-revealed")).toBe(false);
  });

  it("watches its pages against its own box with one observer, marks the page the observer calls away, and leaves its strip without a layer once it rests", () => {
    vi.useFakeTimers();
    const watched: { readonly root: Element | null; readonly targets: Set<Element>; readonly callback: IntersectionObserverCallback }[] = [];
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        readonly record: (typeof watched)[number];
        constructor(callback: IntersectionObserverCallback, options?: IntersectionObserverInit) {
          this.record = { root: options?.root instanceof Element ? options.root : null, targets: new Set(), callback };
          watched.push(this.record);
        }
        observe(target: Element): void {
          this.record.targets.add(target);
        }
        unobserve(target: Element): void {
          this.record.targets.delete(target);
        }
        disconnect(): void {
          this.record.targets.clear();
        }
      },
    );
    try {
      const { root, strip } = renderHome({ reducedMotion: "always" });
      expect(watched).toHaveLength(1);
      expect(watched[0]!.root).toBe(root);
      const panes = [...root.querySelectorAll<HTMLElement>("[data-layered-pane]")];
      expect(panes.length).toBeGreaterThan(1);
      for (const pane of panes) expect(watched[0]!.targets.has(pane)).toBe(true);
      act(() => watched[0]!.callback([{ target: panes[1]!, isIntersecting: false } as unknown as IntersectionObserverEntry], {} as IntersectionObserver));
      expect(panes[1]!.hasAttribute("data-offscreen")).toBe(true);
      expect(panes[0]!.hasAttribute("data-offscreen")).toBe(false);
      act(() => void vi.advanceTimersByTime(1000));
      expect(strip().style.willChange).toBe("");
      expect(strip().style.transform.startsWith("translate3d")).toBe(false);
    } finally {
      vi.useRealTimers();
      vi.unstubAllGlobals();
    }
  });

  it("keeps inactive preview grids painted while ignoring pointer, focus and open commands", () => {
    const opened = vi.fn();
    const revealed = vi.fn();
    const { root, strip, cardOf } = renderHome({ interactive: false, reducedMotion: "always", onOpenedIdChange: opened, onRevealedIdChange: revealed });
    expect(root.dataset.pan).toBe("none");
    expect(root.querySelector("[data-layered-overlay]")?.hasAttribute("inert")).toBe(true);
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    fireEvent.focus(cardOf("board").querySelector("a")!);
    fireEvent.click(within(cardOf("board")).getByRole("button", { name: "Open Board" }));
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(0%, 0%, 0)"));
    expect(opened).not.toHaveBeenCalled();
    expect(revealed).not.toHaveBeenCalled();
  });

  it("leaves an inactive ancestor's controlled opened pane available without handling Escape or stealing focus", () => {
    const opened = vi.fn();
    const outside = document.createElement("button");
    document.body.append(outside);
    outside.focus();
    const { root, strip } = renderHome({ interactive: false, openedId: "board", routing: "none", reducedMotion: "always", onOpenedIdChange: opened });
    expect(pane(root, "board").hasAttribute("inert")).toBe(false);
    expect(document.activeElement).toBe(outside);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    expect(screen.queryByRole("button", { name: "Overview" })).toBeNull();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(opened).not.toHaveBeenCalled();
    outside.remove();
  });

  it("stacks an inert strip, one dialog-level glass and nine card regions in reading order", () => {
    const { root, strip, veil } = renderHome();
    expect(root.dataset.mode).toBe("strip");
    expect(strip().style.width).toBe("300%");
    expect(strip().style.height).toBe("300%");
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(0%, 0%, 0)"));
    const panes = [...root.querySelectorAll<HTMLElement>("[data-layered-pane]")];
    expect(panes.map((element) => element.dataset.layeredPane)).toEqual([...HOME]);
    for (const element of panes) {
      expect(element.hasAttribute("inert")).toBe(true);
      expect(element.getAttribute("aria-hidden")).toBe("true");
      expect(element.getAttribute("role")).toBeNull();
    }
    expect(strip().hasAttribute("data-layered-backdrop")).toBe(true);
    expect(root.querySelectorAll(".ui-veil")).toHaveLength(1);
    expect(veil()!.getAttribute("data-level")).toBe("dialog");
    expect(veil()!.dataset.veil).toBe("whole");
    const group = screen.getByRole("group", { name: "Quizzes" });
    const regions = within(group).getAllByRole("region");
    expect(regions.map((region) => region.getAttribute("aria-labelledby"))).toEqual(HOME.map((id) => `card-${id}`));
    expect(regions.map((region) => region.textContent?.replace(/\s+/gu, ""))).toEqual(HOME.map((id) => `${LABEL(id)}restingOpen${LABEL(id)}`));
  });

  it("zooms only while the pointer is over the explore control", () => {
    const { cardOf } = renderHome({ reducedMotion: "always" });
    const host = cardOf("board").closest<HTMLElement>("[data-layered-card]")!;
    fireEvent.pointerOver(cardOf("board"), { pointerType: "mouse" });
    expect(host.hasAttribute("data-revealed")).toBe(false);
    hoverZoom(cardOf("board"));
    expect(host.hasAttribute("data-revealed")).toBe(true);
    fireEvent.pointerOut(zoomControl(cardOf("board")), { pointerType: "mouse", relatedTarget: cardOf("board") });
    expect(host.hasAttribute("data-revealed")).toBe(false);
  });

  it("does not zoom an explore control the pointer was already on when a level becomes active", () => {
    const view = (interactive: boolean) => <LayeredOverview panes={pages(HOME)} cells={GRID} renderCard={card} labels={LABELS} lifecycle={LATER} reducedMotion="always" interactive={interactive} />;
    const result = render(view(false));
    const board = () => result.container.querySelector<HTMLElement>('[data-layered-card="board"] section')!;
    fireEvent.pointerMove(window, { pointerType: "mouse", clientX: 120, clientY: 80 });
    result.rerender(view(true));
    hoverZoom(board());
    expect(board().closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
    fireEvent.pointerMove(zoomControl(board()), { pointerType: "mouse", clientX: 120 + LAYERED_ZOOM_MOVE_PX, clientY: 80 });
    expect(board().closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
    leaveZoom(board());
    hoverZoom(board());
    expect(board().closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(true);
    result.rerender(view(false));
    fireEvent.pointerMove(window, { pointerType: "mouse", clientX: 400, clientY: 80 });
    result.rerender(view(true));
    hoverZoom(board());
    expect(board().closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
    fireEvent.pointerMove(zoomControl(board()), { pointerType: "mouse", clientX: 400 + LAYERED_ZOOM_MUCH_PX, clientY: 80 });
    expect(board().closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(true);
  });

  it("only centers the level while the pointer hovers the explore control, and clears the page (glass hidden, chrome told) while it is pressed", () => {
    const chrome = vi.fn(() => null);
    const revealed = vi.fn();
    const { strip, veil, cardOf } = renderHome({ reducedMotion: "always", renderChrome: chrome, onRevealedIdChange: revealed });
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    expect(veil()!.dataset.veil).toBe("whole");
    expect(veil()!.style.visibility).toBe("visible");
    expect(cardOf("board").closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(true);
    expect(cardOf("board").closest("[data-layered-card]")!.hasAttribute("data-cleared")).toBe(false);
    expect(within(cardOf("board")).getByText("revealed")).toBeTruthy();
    expect(chrome).toHaveBeenLastCalledWith({ revealed: false, opened: false });
    expect(revealed).toHaveBeenLastCalledWith("board", "pointer");
    pressZoom(cardOf("board"));
    expect(veil()!.dataset.veil).toBe("clear");
    expect(veil()!.style.visibility).toBe("hidden");
    expect(cardOf("board").closest("[data-layered-card]")!.hasAttribute("data-cleared")).toBe(true);
    expect(chrome).toHaveBeenLastCalledWith({ revealed: true, opened: false });
    releaseZoom(cardOf("board"));
    expect(veil()!.dataset.veil).toBe("whole");
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    pressZoom(cardOf("board"));
    leaveZoom(cardOf("board"), { pointerType: "mouse" });
    expect(veil()!.dataset.veil).toBe("whole");
    expect(veil()!.style.visibility).toBe("visible");
    expect(chrome).toHaveBeenLastCalledWith({ revealed: false, opened: false });
    expect(revealed).toHaveBeenLastCalledWith(null);
  });

  it("re-renders only the cards whose reveal changed", () => {
    const rendered: string[] = [];
    const counting = (pane: LayeredPane, state: LayeredCardState) => (rendered.push(pane.id), card(pane, state));
    const { cardOf } = renderHome({ reducedMotion: "always", renderCard: counting });
    rendered.length = 0;
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    expect(rendered).toEqual(["board"]);
    rendered.length = 0;
    hoverZoom(cardOf("cooling"), { pointerType: "mouse" });
    expect(rendered.sort()).toEqual(["board", "cooling"]);
  });

  it("never reveals on a touch pointer", () => {
    const { veil, cardOf } = renderHome({ reducedMotion: "always" });
    hoverZoom(cardOf("board"), { pointerType: "touch" });
    expect(cardOf("board").closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
    expect(veil()!.dataset.veil).toBe("whole");
  });

  it("keeps every card visible while the pointer hovers one", () => {
    const { cardOf } = renderHome({ reducedMotion: "always" });
    const host = (id: string) => cardOf(id).closest<HTMLElement>("[data-layered-card]")!;
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    expect(host("board").hasAttribute("data-revealed")).toBe(true);
    for (const id of HOME) {
      expect(host(id).querySelector<HTMLElement>(":scope > *")?.style.opacity ?? "", id).toBe("");
      expect(host(id).hasAttribute("data-concealed"), id).toBe(false);
      expect(host(id).hasAttribute("data-tinted"), id).toBe(false);
    }
  });

  it("hides every other card while the pointer presses the explore control and restores them on release", () => {
    const { cardOf } = renderHome({ reducedMotion: "always" });
    const host = (id: string) => cardOf(id).closest<HTMLElement>("[data-layered-card]")!;
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    pressZoom(cardOf("board"));
    const opacity = (id: string) => host(id).querySelector<HTMLElement>(":scope > *")?.style.opacity ?? "";
    expect(host("board").dataset.reveal).toBe("pointer");
    expect(opacity("board")).toBe("");
    expect(host("board").hasAttribute("data-concealed")).toBe(false);
    expect(host("board").hasAttribute("data-tinted")).toBe(true);
    for (const id of HOME) {
      if (id === "board") continue;
      expect(opacity(id), id).toBe("0");
      expect(host(id).hasAttribute("data-concealed"), id).toBe(true);
      expect(host(id).hasAttribute("data-tinted"), id).toBe(false);
      expect(host(id).hasAttribute("aria-hidden"), id).toBe(false);
    }
    releaseZoom(cardOf("board"));
    for (const id of HOME) {
      expect(opacity(id), id).toBe("");
      expect(host(id).hasAttribute("data-concealed"), id).toBe(false);
      expect(host(id).hasAttribute("data-tinted"), id).toBe(false);
    }
  });

  it("keeps every card visible when keyboard focus reveals one", () => {
    const { cardOf } = renderHome({ reducedMotion: "always" });
    const host = (id: string) => cardOf(id).closest<HTMLElement>("[data-layered-card]")!;
    act(() => within(cardOf("badges")).getByRole("link", { name: "Badges" }).focus());
    expect(host("badges").dataset.reveal).toBe("focus");
    for (const id of HOME) {
      expect(host(id).querySelector<HTMLElement>(":scope > *")?.style.opacity ?? "", id).toBe("");
      expect(host(id).hasAttribute("data-concealed"), id).toBe(false);
      expect(host(id).hasAttribute("data-tinted"), id).toBe(false);
    }
  });

  it("hides the other cards of a swipe grid while the pointer presses one", () => {
    const { cardOf } = renderHome({ mode: "swipe", reducedMotion: "always" });
    const host = (id: string) => cardOf(id).closest<HTMLElement>("[data-layered-card]")!;
    hoverZoom(cardOf("cooling"), { pointerType: "mouse" });
    pressZoom(cardOf("cooling"));
    expect(host("cooling").dataset.reveal).toBe("pointer");
    expect(host("cooling").hasAttribute("data-tinted")).toBe(true);
    expect(host("learner").hasAttribute("data-tinted")).toBe(false);
    expect(host("learner").querySelector<HTMLElement>(":scope > *")?.style.opacity).toBe("0");
    expect(host("cooling").querySelector<HTMLElement>(":scope > *")?.style.opacity ?? "").toBe("");
  });

  it("glides 500 ms from the CURRENT offset and cuts the hole from it every frame", () => {
    fakeClock();
    const { strip, veil, cardOf } = renderHome({ reducedMotion: "never" });
    hoverZoom(cardOf("cooling"), { pointerType: "mouse" });
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(0%, 0%, 0)"));
    expect(veil()!.dataset.veil).toBe("whole");
    frames(400);
    const middle = offsetOf(strip().style.transform, 3, 3);
    expect(middle.x).toBeGreaterThan(1.5);
    expect(middle.x).toBeLessThan(2);
    expect(middle.y).toBeCloseTo(middle.x / 2, 3);
    pressZoom(cardOf("cooling"));
    const expected = veilClip({ column: 2, row: 1 }, middle);
    expect(expected.kind).toBe("hole");
    expect(veil()!.dataset.veil).toBe("hole");
    const painted = numbers(veil()!.style.clipPath);
    const wanted = numbers(veilClipPath(expected));
    expect(painted).toHaveLength(wanted.length);
    painted.forEach((value, index) => expect(value).toBeCloseTo(wanted[index]!, 2));
    frames(200);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-66.6667%, -33.3333%, 0)"));
    expect(veil()!.dataset.veil).toBe("clear");
  });

  it("keeps its warm queue and a running glide when the app re-renders with fresh but equal panes and cells", () => {
    fakeClock();
    const view = () => <LayeredOverview panes={pages(HOME)} cells={{ ...GRID }} renderCard={card} labels={LABELS} lifecycle={{ budget: 9, warmStartMs: 100, warmIntervalMs: 100 }} reducedMotion="never" />;
    const { rerender, container } = render(view());
    for (let step = 0; step < 6; step += 1) {
      frames(40);
      rerender(view());
    }
    expect(container.querySelectorAll("[data-page]").length).toBeGreaterThan(0);
    hoverZoom(container.querySelector<HTMLElement>('[data-layered-card="cooling"] section')!, { pointerType: "mouse" });
    frames(100);
    rerender(view());
    frames(100);
    const middle = offsetOf(container.querySelector<HTMLElement>("[data-layered-strip]")!.style.transform, 3, 3);
    expect(middle.x).toBeGreaterThan(0);
    expect(middle.x).toBeLessThan(2);
  });

  it("follows the mouse across the strip, closing 12 % of the gap per 60 Hz frame by elapsed time, and settles exactly", () => {
    fakeClock();
    const { root, strip } = renderHome({ reducedMotion: "never" });
    vi.spyOn(root, "getBoundingClientRect").mockReturnValue({ left: 0, top: 0, width: 900, height: 900, right: 900, bottom: 900, x: 0, y: 0, toJSON: () => ({}) });
    act(() => void window.dispatchEvent(new PointerEvent("pointermove", { clientX: 900, clientY: 450, pointerType: "mouse" })));
    frames(16);
    expect(offsetOf(strip().style.transform, 3, 3).x).toBeCloseTo(2 * followFactor(16), 3);
    frames(3000);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-66.6667%, -33.3333%, 0)"));
  });

  it("pans as far in the same time whether the browser paints sixty frames a second or ten", () => {
    const after = (frameMs: number): number => {
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "performance", "Date"] });
      let next = 0;
      const queued = new Map<number, FrameRequestCallback>();
      vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => (queued.set((next += 1), callback), next));
      vi.stubGlobal("cancelAnimationFrame", (handle: number) => void queued.delete(handle));
      const { root, strip, unmount } = renderHome({ reducedMotion: "never" });
      sized(root);
      moveMouse(900, 450);
      for (let spent = 0; spent < 300; spent += frameMs) {
        act(() => void vi.advanceTimersByTime(frameMs));
        const due = [...queued.values()];
        queued.clear();
        act(() => due.forEach((callback) => callback(performance.now())));
      }
      const x = offsetOf(strip().style.transform, 3, 3).x;
      unmount();
      vi.useRealTimers();
      vi.unstubAllGlobals();
      return x;
    };
    const [smooth, slow] = [after(1000 / 60), after(100)];
    expect(smooth).toBeCloseTo(2 * followFactor(300), 2);
    expect(slow).toBeCloseTo(smooth, 2);
  });

  it("pans and glides by default whatever the device says about motion, and gives way to a device that asks for less only for an app that says `auto`", () => {
    fakeClock();
    vi.stubGlobal("matchMedia", (query: string) => ({ matches: query.includes("reduce"), media: query, onchange: null, addEventListener: () => undefined, removeEventListener: () => undefined, addListener: () => undefined, removeListener: () => undefined, dispatchEvent: () => false }));
    const moving = renderHome();
    sized(moving.root);
    expect(moving.root.dataset.pan).toBe("pointer");
    moveMouse(900, 900);
    frames(3000);
    expect(flatten(moving.strip().style.transform)).toBe(flatten("translate3d(-66.6667%, -66.6667%, 0)"));
    hoverZoom(moving.cardOf("learner"), { pointerType: "mouse" });
    expect(flatten(moving.strip().style.transform)).toBe(flatten("translate3d(-66.6667%, -66.6667%, 0)"));
    frames(250);
    const middle = offsetOf(moving.strip().style.transform, 3, 3);
    expect(middle.x).toBeGreaterThan(0);
    expect(middle.x).toBeLessThan(2);
    frames(300);
    expect(flatten(moving.strip().style.transform)).toBe(flatten("translate3d(0%, 0%, 0)"));
    moving.unmount();
    const still = renderHome({ reducedMotion: "auto" });
    sized(still.root);
    expect(still.root.dataset.pan).toBe("none");
    moveMouse(900, 900);
    frames(3000);
    expect(flatten(still.strip().style.transform)).toBe(flatten("translate3d(0%, 0%, 0)"));
    hoverZoom(still.cardOf("prefs"), { pointerType: "mouse" });
    expect(flatten(still.strip().style.transform)).toBe(flatten("translate3d(-66.6667%, -66.6667%, 0)"));
  });

  it("reveals on keyboard focus and conceals when focus leaves the card", () => {
    const { veil, cardOf } = renderHome({ reducedMotion: "always" });
    const link = within(cardOf("badges")).getByRole("link", { name: "Badges" });
    act(() => link.focus());
    expect(veil()!.dataset.veil).toBe("whole");
    expect(cardOf("badges").closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(true);
    const button = within(cardOf("badges")).getByRole("button");
    act(() => button.focus());
    expect(veil()!.dataset.veil).toBe("whole");
    fireEvent.keyDown(button, { key: "Enter" });
    expect(veil()!.dataset.veil).toBe("clear");
    fireEvent.keyUp(button, { key: "Enter" });
    expect(veil()!.dataset.veil).toBe("whole");
    act(() => button.blur());
    expect(veil()!.dataset.veil).toBe("whole");
    expect(cardOf("badges").closest("[data-layered-card]")!.hasAttribute("data-revealed")).toBe(false);
  });

  it("opens a card as a focused, labelled region and returns focus to the card on Escape", () => {
    const opened = vi.fn();
    const { root, veil } = renderHome({ reducedMotion: "always", onOpenedIdChange: opened });
    fireEvent.click(screen.getByRole("button", { name: "Open Heating" }));
    expect(window.location.hash).toBe("#heating");
    expect(opened).toHaveBeenLastCalledWith("heating");
    expect(screen.queryByRole("group", { name: "Quizzes" })).toBeNull();
    expect(veil()).toBeNull();
    const region = screen.getByRole("region", { name: "Heating" });
    expect(region).toBe(pane(root, "heating"));
    expect(region.hasAttribute("inert")).toBe(false);
    expect(region.hasAttribute("data-opened")).toBe(true);
    expect(document.activeElement).toBe(region);
    expect(pane(root, "cooling").hasAttribute("inert")).toBe(true);
    expect(root.querySelector("[data-layered-overview-button]")!.textContent?.trim()).toBe("Overview");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(window.location.hash).toBe("");
    expect(opened).toHaveBeenLastCalledWith(null);
    expect(screen.getByRole("group", { name: "Quizzes" })).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole("link", { name: "Heating" }));
    expect(root.querySelector("[data-layered-overview-button]")).toBeNull();
  });

  it("closes with the Overview button", () => {
    renderHome({ reducedMotion: "always" });
    fireEvent.click(screen.getByRole("button", { name: "Open Demand" }));
    fireEvent.click(screen.getByRole("button", { name: "Overview" }));
    expect(openedPane()).toBeNull();
    expect(document.activeElement).toBe(screen.getByRole("link", { name: "Demand" }));
  });

  it("shows no Overview button of its own for an app that names none, whose chrome closes the page and keeps the focus", () => {
    const { overview: _, ...named } = LABELS;
    function App(): React.ReactElement {
      const [openedId, setOpenedId] = React.useState<string | null>("demand");
      return (
        <>
          <button type="button" onClick={() => setOpenedId(null)}>
            Back to all
          </button>
          <LayeredOverview panes={pages(HOME)} cells={GRID} renderCard={card} labels={named} lifecycle={LATER} reducedMotion="always" routing="none" openedId={openedId} onOpenedIdChange={setOpenedId} />
        </>
      );
    }
    const { container } = render(<App />);
    expect(openedPane()?.dataset.layeredPane).toBe("demand");
    expect(container.querySelector("[data-layered-overview-button]")).toBeNull();
    const chrome = screen.getByRole("button", { name: "Back to all" });
    act(() => chrome.focus());
    fireEvent.click(chrome);
    expect(openedPane()).toBeNull();
    expect(document.activeElement).toBe(chrome);
    fireEvent.click(screen.getByRole("button", { name: "Open Board" }));
    expect(openedPane()?.dataset.layeredPane).toBe("board");
    expect(container.querySelector("[data-layered-overview-button]")).toBeNull();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(openedPane()).toBeNull();
    expect(window.location.hash).toBe("");
  });

  it("follows hash changes and leaves a hash naming no pane alone", () => {
    renderHome({ reducedMotion: "always" });
    act(() => {
      window.location.hash = "#intro";
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    });
    expect(screen.getByRole("region", { name: "Intro" })).toBeTruthy();
    act(() => {
      window.history.replaceState(null, "", "/");
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    });
    expect(openedPane()).toBeNull();
    act(() => {
      window.location.hash = "#main";
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    });
    expect(window.location.hash).toBe("#main");
    expect(screen.getByRole("group", { name: "Quizzes" })).toBeTruthy();
  });

  it("deep-links a page: only that page mounts, at its cell, without cards or glass", () => {
    window.history.replaceState(null, "", "/#badges");
    const rendered: string[] = [];
    const opened = vi.fn();
    const { root, strip, veil } = renderHome({ onOpenedIdChange: opened }, rendered);
    expect(new Set(rendered)).toEqual(new Set(["badges"]));
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(0%, -66.6667%, 0)"));
    expect(veil()).toBeNull();
    expect(root.querySelector("[data-layered-overlay]")).toBeNull();
    expect(screen.getByRole("region", { name: "Badges" }).textContent).toBe("Badges page (open)");
    expect(opened).toHaveBeenCalledWith("badges");
    expect(window.location.hash).toBe("#badges");
  });

  it("stays controlled: it requests changes and shows what it is given", () => {
    const requested = vi.fn();
    const { rerender } = render(<LayeredOverview panes={pages(HOME)} cells={GRID} renderCard={card} labels={LABELS} lifecycle={LATER} reducedMotion="always" openedId="physics" onOpenedIdChange={requested} />);
    expect(screen.getByRole("region", { name: "Physics" })).toBeTruthy();
    expect(window.location.hash).toBe("#physics");
    fireEvent.click(screen.getByRole("button", { name: "Overview" }));
    expect(requested).toHaveBeenLastCalledWith(null);
    expect(screen.getByRole("region", { name: "Physics" })).toBeTruthy();
    rerender(<LayeredOverview panes={pages(HOME)} cells={GRID} renderCard={card} labels={LABELS} lifecycle={LATER} reducedMotion="always" openedId={null} onOpenedIdChange={requested} />);
    expect(openedPane()).toBeNull();
    expect(window.location.hash).toBe("");
  });

  it("keeps at most `budget` pages mounted and releases the least recently touched pristine one", () => {
    const { root, cardOf } = renderHome({ reducedMotion: "always", lifecycle: { ...LATER, budget: 2 }, windowing: { radius: 9 } });
    const mounted = () => [...root.querySelectorAll<HTMLElement>("[data-page]")].map((element) => element.dataset.page).sort();
    for (const id of ["learner", "physics", "intro"]) {
      hoverZoom(cardOf(id), { pointerType: "mouse" });
      leaveZoom(cardOf(id), { pointerType: "mouse" });
      expect(mounted().length).toBeLessThanOrEqual(2);
    }
    expect(mounted()).toEqual(["intro", "physics"]);
    expect(within(pane(root, "learner")).getByRole("status", { name: "Learner is waiting to start", hidden: true })).toBeTruthy();
  });

  it("warms pages in cell order and releases pristine ones by time, keeping the one behind the overview", () => {
    fakeClock();
    const { root } = renderHome({ reducedMotion: "always", lifecycle: { budget: 3, warmStartMs: 100, warmIntervalMs: 100, suspendIdleMs: 1_000, sweepMs: 100 } });
    const mounted = () => [...root.querySelectorAll<HTMLElement>("[data-page]")].map((element) => element.dataset.page);
    frames(99);
    expect(mounted()).toEqual([]);
    frames(1);
    expect(mounted()).toEqual(["learner"]);
    frames(200);
    expect(mounted()).toEqual(["learner", "physics", "intro"]);
    frames(5_000);
    expect(mounted()).toEqual(["learner"]);
  });

  it("boots the pages at once, in cell order and within the budget, when the warm pace is zero", () => {
    const all = renderHome({ reducedMotion: "always", lifecycle: { budget: 9, warmStartMs: 0, warmIntervalMs: 0 } });
    expect([...all.root.querySelectorAll<HTMLElement>("[data-page]")].map((element) => element.dataset.page)).toEqual([...HOME]);
    all.unmount();
    const some = renderHome({ reducedMotion: "always", lifecycle: { budget: 3, warmStartMs: 0, warmIntervalMs: 0 } });
    expect([...some.root.querySelectorAll<HTMLElement>("[data-page]")].map((element) => element.dataset.page)).toEqual(["learner", "physics", "intro"]);
  });

  it("gives a DOM-only page no poster but shows a poster function's still once released", () => {
    const poster = "data:image/png;base64,AAAA";
    const { container } = render(
      <LayeredOverview
        panes={pages(["dom", "canvas"], [], { dom: { capturePoster: capturePosterFromCanvases }, canvas: { capturePoster: () => poster } })}
        cells={{ dom: { column: 0, row: 0 }, canvas: { column: 1, row: 0 } }}
        renderCard={card}
        labels={LABELS}
        lifecycle={{ ...LATER, budget: 1 }}
        reducedMotion="always"
      />,
    );
    const root = container.querySelector<HTMLElement>("[data-layered-overview]")!;
    const cardOf = (id: string) => root.querySelector<HTMLElement>(`[data-layered-card="${id}"] section`)!;
    for (const id of ["dom", "canvas", "dom"]) {
      hoverZoom(cardOf(id), { pointerType: "mouse" });
      leaveZoom(cardOf(id), { pointerType: "mouse" });
    }
    expect(pane(root, "canvas").querySelector("img")!.getAttribute("src")).toBe(poster);
    hoverZoom(cardOf("canvas"), { pointerType: "mouse" });
    expect(pane(root, "dom").querySelector("img")).toBeNull();
    expect(within(pane(root, "dom")).getByRole("status", { name: "Dom is waiting to start", hidden: true })).toBeTruthy();
  });

  it("isolates a crashing page behind its failed label", () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    const broken: Partial<LayeredPane> = {
      render: () => {
        throw new Error("boom");
      },
    };
    render(<LayeredOverview panes={pages(HOME, [], { board: broken })} cells={GRID} renderCard={card} labels={LABELS} lifecycle={LATER} reducedMotion="always" />);
    hoverZoom(document.querySelector<HTMLElement>('[data-layered-card="board"] section')!, { pointerType: "mouse" });
    hoverZoom(document.querySelector<HTMLElement>('[data-layered-card="cooling"] section')!, { pointerType: "mouse" });
    expect(document.querySelector('[data-layered-pane="board"] [role="alert"]')!.textContent).toBe("Board could not be loaded.");
    expect(document.querySelector('[data-layered-pane="cooling"] [data-page]')!.textContent).toBe("Cooling page");
  });

  it("keeps placeholders only near the view, so 148 panes cost four placeholders at rest", () => {
    const ids = Array.from({ length: 148 }, (_, index) => `app${index}`);
    const cells = Object.fromEntries(centeredLastRowCells(148).map((cell, index) => [ids[index]!, cell]));
    const { container } = render(<LayeredOverview panes={pages(ids)} cells={cells} renderCard={card} labels={LABELS} lifecycle={LATER} reducedMotion="always" />);
    expect(container.querySelectorAll("[data-layered-pane]")).toHaveLength(148);
    expect(container.querySelectorAll('[data-layered-pane] [role="status"]')).toHaveLength(4);
    expect(container.querySelector<HTMLElement>("[data-layered-strip]")!.style.width).toBe("1300%");
  });

  it("never pans under reduced motion, with `pan=\"none\"` or for a touch pointer, and says on its root whether the mouse pans", () => {
    fakeClock();
    for (const [props, pan, pointerType] of [[{ reducedMotion: "always" }, "none", "mouse"], [{ reducedMotion: "never", pan: "none" }, "none", "mouse"], [{ reducedMotion: "never" }, "pointer", "touch"], [{ reducedMotion: "never" }, "pointer", "mouse"]] as const) {
      const { root, strip, unmount } = renderHome(props);
      sized(root);
      expect(root.dataset.pan).toBe(pan);
      moveMouse(900, 900, pointerType);
      frames(3000);
      expect(flatten(strip().style.transform)).toBe(flatten(pan === "pointer" && pointerType === "mouse" ? "translate3d(-66.6667%, -66.6667%, 0)" : "translate3d(0%, 0%, 0)"));
      unmount();
    }
  });

  it("holds the revealed page while the mouse moves over its card, and pans again once the mouse is between the cards", () => {
    fakeClock();
    const { root, strip, veil, cardOf } = renderHome({ reducedMotion: "never" });
    sized(root);
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    frames(600);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    expect(veil()!.dataset.veil).toBe("whole");
    moveMouse(900, 900);
    frames(600);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    leaveZoom(cardOf("board"), { pointerType: "mouse" });
    expect(veil()!.dataset.veil).toBe("whole");
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    moveMouse(0, 900);
    frames(3000);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(0%, -66.6667%, 0)"));
    expect(veil()!.dataset.veil).toBe("whole");
  });

  it("reports the pointer while a card stays zoomed, without moving that page", () => {
    fakeClock();
    const camera = vi.fn();
    const { root, strip, cardOf } = renderHome({ reducedMotion: "never", onCameraChange: camera });
    sized(root);
    hoverZoom(cardOf("board"), { pointerType: "mouse" });
    frames(600);
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
    camera.mockClear();
    moveMouse(900, 900);
    frames(600);
    expect(camera).toHaveBeenLastCalledWith({ x: 1, y: 1 });
    expect(flatten(strip().style.transform)).toBe(flatten("translate3d(-33.3333%, -33.3333%, 0)"));
  });

});

describe("LayeredOverview swipe", () => {
  /** 📐️ A 900 × 900 view, as the swipe measures it. */
  const measured = (root: HTMLElement) => {
    Object.defineProperty(root, "clientWidth", { configurable: true, value: 900 });
    Object.defineProperty(root, "clientHeight", { configurable: true, value: 900 });
  };
  /** 👆️ A finger (or the mouse) from one point to another in `steps` moves over `ms`, lifted at the end unless `hold`. */
  const swipe = (target: HTMLElement, from: readonly [number, number], to: readonly [number, number], ms: number, options: { readonly steps?: number; readonly pointerType?: string; readonly hold?: boolean; readonly pointerId?: number } = {}) => {
    const { steps = 10, pointerType = "touch", hold = false, pointerId = 1 } = options;
    const at = (index: number) => ({ clientX: from[0] + ((to[0] - from[0]) * index) / steps, clientY: from[1] + ((to[1] - from[1]) * index) / steps });
    fireEvent.pointerDown(target, { pointerId, pointerType, ...at(0) });
    for (let index = 1; index <= steps; index += 1) {
      act(() => void vi.advanceTimersByTime(ms / steps));
      fireEvent.pointerMove(target, { pointerId, pointerType, ...at(index) });
    }
    if (!hold) fireEvent.pointerUp(target, { pointerId, pointerType, ...at(steps) });
  };
  const swipeHome = (props: Partial<LayeredOverviewProps> = {}, rendered: string[] = []) => {
    fakeClock();
    const home = renderHome({ mode: "swipe", ...props }, rendered);
    measured(home.root);
    return { ...home, cards: () => home.root.querySelector<HTMLElement>("[data-layered-overlay]")!, at: () => cellsAt(home.strip(), 3, 3) };
  };
  /** 🧭️ The strip's offset in cells, to the precision its percent transform keeps. */
  const cellsAt = (strip: HTMLElement, columns: number, rows: number) => {
    const { x, y } = offsetOf(strip.style.transform, columns, rows);
    return { x: Math.round(x * 1e4) / 1e4 + 0, y: Math.round(y * 1e4) / 1e4 + 0 };
  };

  it("mirrors public settled swipe pages across an inactive overview without emitting commands", () => {
    const changed = vi.fn();
    const props = { panes: pages(swipeVectors.pages), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, mode: "swipe" as const, interactive: false, routing: "none" as const, onSwipeIdChange: changed };
    const result = render(<LayeredOverview {...props} swipeId="learner" />);
    const root = result.container.querySelector<HTMLElement>("[data-layered-overview]")!;
    const strip = root.querySelector<HTMLElement>("[data-layered-strip]")!;
    const rows = chunk(swipeVectors.pages, swipeVectors.columns);
    for (const vector of swipeVectors.steps) {
      result.rerender(<LayeredOverview {...props} swipeId={vector.page} />);
      const row = rows.findIndex((entry) => entry.includes(vector.page));
      const oracle = { x: rows[row]!.indexOf(vector.page), y: row };
      expect(cellsAt(strip, 3, 3)).toEqual(vector.offset);
      expect(cellsAt(strip, 3, 3)).toEqual(oracle);
      expect(root.dataset.layeredResting).toBe(vector.page);
    }
    result.rerender(<LayeredOverview {...props} swipeId="unknown" />);
    expect(cellsAt(strip, 3, 3)).toEqual(swipeVectors.steps.at(-1)!.offset);
    expect(changed).not.toHaveBeenCalled();
  });

  it("does not reclaim stale focused-card position after a real gesture and unrelated rerender", () => {
    const props = { panes: pages(HOME), cells: GRID, renderCard: card, labels: LABELS, lifecycle: LATER, mode: "swipe" as const, routing: "none" as const, revealedId: null };
    const home = swipeHome(props);
    const link = within(home.root).getByRole("link", { name: "Learner" });
    act(() => link.focus());
    swipe(home.root, [600, 450], [300, 450], 100);
    frames(400);
    expect(home.root.dataset.layeredResting).toBe("physics");
    home.rerender(<LayeredOverview {...props} labels={{ ...LABELS }} cells={{ ...GRID }} />);
    frames(400);
    expect(home.root.dataset.layeredResting).toBe("physics");
    expect(home.at()).toEqual({ x: 1, y: 0 });
    expect(document.activeElement).toBe(link);
  });

  it("publishes only settled page ids through normal and wrapped touch swipes", () => {
    const changed = vi.fn();
    const { root } = swipeHome({ onSwipeIdChange: changed });
    expect(changed).toHaveBeenLastCalledWith("learner");
    changed.mockClear();
    for (const vector of swipeVectors.gestures) {
      swipe(root, vector.from as [number, number], vector.to as [number, number], 100);
      expect(changed).not.toHaveBeenCalled();
      frames(400);
      expect(changed).toHaveBeenCalledExactlyOnceWith(vector.page);
      expect(root.dataset.layeredResting).toBe(vector.page);
      changed.mockClear();
    }
  });

  it("lays the cards on a layer of the strip's own grid that moves with it, each centred in its page's cell, one glass below them", () => {
    const { root, strip, cards } = swipeHome();
    expect(root.dataset.mode).toBe("swipe");
    expect(root.dataset.pan).toBe("none");
    expect(root.style.touchAction).toBe("pinch-zoom");
    expect(root.querySelectorAll(".ui-veil")).toHaveLength(1);
    expect(cards()).toBe(screen.getByRole("group", { name: "Quizzes" }));
    expect([cards().style.width, cards().style.height, cards().style.gridTemplateColumns]).toEqual(["300%", "300%", "repeat(3, minmax(0, 1fr))"]);
    expect(cards().style.transform).toBe(strip().style.transform);
    const placed = [...cards().querySelectorAll<HTMLElement>("[data-layered-cell]")];
    expect(placed.map((cell) => [cell.dataset.layeredCell, Number(cell.style.gridColumn) - 1, Number(cell.style.gridRow) - 1])).toEqual(HOME.map((id) => [id, GRID[id]!.column, GRID[id]!.row]));
    for (const cell of placed) {
      expect(cell.className.split(" ")).toEqual(expect.arrayContaining(["pointer-events-none", "items-stretch", "overflow-y-auto", "[:where(&)_*]:touch-pinch-zoom"]));
      expect(cell.style.touchAction, "a cell that may scroll is a scroll container, so it must refuse the browser's pan itself").toBe("pinch-zoom");
    }
    expect(within(cards()).getAllByRole("region").map((region) => region.getAttribute("aria-labelledby"))).toEqual(HOME.map((id) => `card-${id}`));
  });

  it("carries the strip along the axis a swipe takes first and settles it on the neighbouring cell, cards and all", () => {
    const { root, strip, cards, at } = swipeHome();
    swipe(root, [600, 450], [300, 470], 100);
    frames(400);
    expect(at()).toEqual({ x: 1, y: 0 });
    expect(cards().style.transform).toBe(strip().style.transform);
    swipe(root, [450, 600], [430, 300], 100);
    frames(400);
    expect(at()).toEqual({ x: 1, y: 1 });
    swipe(root, [300, 450], [600, 450], 100);
    frames(400);
    expect(at()).toEqual({ x: 0, y: 1 });
    swipe(root, [450, 300], [450, 600], 100);
    frames(400);
    expect(at()).toEqual({ x: 0, y: 0 });
  });

  it("follows the finger while it swipes, moves on after a quarter of the view however slow, and stays after a short slow swipe", () => {
    const { root, at } = swipeHome();
    swipe(root, [600, 450], [420, 450], 2000, { hold: true });
    expect(at().x).toBeCloseTo(0.2, 6);
    fireEvent.pointerUp(root, { pointerId: 1, pointerType: "touch", clientX: 420, clientY: 450 });
    frames(400);
    expect(at()).toEqual({ x: 0, y: 0 });
    swipe(root, [600, 450], [360, 450], 2000);
    frames(400);
    expect(at()).toEqual({ x: 1, y: 0 });
  });

  it("wraps across every edge like an endless canvas: the far page comes in right beside the view, and once the strip rests the index has wrapped", () => {
    const { root, at } = swipeHome();
    const shifted = (id: string) => [pane(root, id).style.transform, root.querySelector<HTMLElement>(`[data-layered-cell="${id}"]`)!.style.transform];
    swipe(root, [300, 450], [600, 450], 100, { hold: true });
    expect(shifted("intro"), "the last page of the row comes in from the left").toEqual(["translate(-300%, 0%)", "translate(-300%, 0%)"]);
    expect(at()).toEqual({ x: -0.3333, y: 0 });
    fireEvent.pointerUp(root, { pointerId: 1, pointerType: "touch", clientX: 600, clientY: 450 });
    frames(400);
    expect(at(), "the index wrapped to the last column").toEqual({ x: 2, y: 0 });
    expect(shifted("intro")).toEqual(["", ""]);
    swipe(root, [450, 300], [450, 600], 100);
    frames(400);
    expect(at(), "above the top row lies the bottom row").toEqual({ x: 2, y: 2 });
    swipe(root, [600, 450], [300, 450], 100);
    frames(400);
    expect(at(), "right of the last column lies the first").toEqual({ x: 0, y: 2 });
    swipe(root, [450, 600], [450, 300], 100);
    frames(400);
    expect(at(), "below the bottom row lies the top row").toEqual({ x: 0, y: 0 });
    for (const id of HOME) expect(shifted(id), id).toEqual(["", ""]);
  });

  it("completes a wrap at once when a new touch lands during its settle, so the next swipe starts from the wrapped page", () => {
    const { root, at } = swipeHome();
    swipe(root, [300, 450], [600, 450], 100);
    frames(100);
    fireEvent.pointerDown(root, { pointerId: 9, pointerType: "touch", isPrimary: true, clientX: 450, clientY: 450 });
    expect(at()).toEqual({ x: 2, y: 0 });
    expect(pane(root, "intro").style.transform).toBe("");
    fireEvent.pointerUp(root, { pointerId: 9, pointerType: "touch", isPrimary: true, clientX: 450, clientY: 450 });
    swipe(root, [300, 450], [600, 450], 100, { pointerId: 10 });
    frames(400);
    expect(at()).toEqual({ x: 1, y: 0 });
  });

  it("pulls the strip on a rubber band only where the row or column holds no other page, and lets it spring back", () => {
    fakeClock();
    const ids = ["a", "b"];
    const { container } = render(<LayeredOverview panes={pages(ids)} cells={{ a: { column: 0, row: 0 }, b: { column: 1, row: 0 } }} renderCard={card} labels={LABELS} lifecycle={LATER} mode="swipe" />);
    const root = container.querySelector<HTMLElement>("[data-layered-overview]")!;
    measured(root);
    const strip = () => cellsAt(root.querySelector<HTMLElement>("[data-layered-strip]")!, 2, 1);
    swipe(root, [450, 300], [450, 1200], 300, { hold: true });
    expect(strip().y).toBeLessThan(0);
    expect(strip().y).toBeGreaterThan(-0.4);
    fireEvent.pointerUp(root, { pointerId: 1, pointerType: "touch", clientX: 450, clientY: 1200 });
    frames(400);
    expect(strip()).toEqual({ x: 0, y: 0 });
    swipe(root, [300, 450], [600, 450], 100);
    frames(400);
    expect(strip(), "two pages side by side: the other one lies on both sides").toEqual({ x: 1, y: 0 });
  });

  it("lands a swipe into a short row on its occupied columns, as a pan does", () => {
    fakeClock();
    const ids = Array.from({ length: 10 }, (_, index) => `app${index}`);
    const cells = Object.fromEntries(centeredLastRowCells(10).map((cell, index) => [ids[index]!, cell]));
    const { container } = render(<LayeredOverview panes={pages(ids)} cells={cells} renderCard={card} labels={LABELS} lifecycle={LATER} mode="swipe" />);
    const root = container.querySelector<HTMLElement>("[data-layered-overview]")!;
    measured(root);
    const strip = () => cellsAt(root.querySelector<HTMLElement>("[data-layered-strip]")!, 4, 3);
    swipe(root, [450, 600], [450, 300], 100);
    frames(400);
    expect(strip()).toEqual({ x: 0, y: 1 });
    swipe(root, [450, 600], [450, 300], 100);
    frames(400);
    expect(strip()).toEqual({ x: 1, y: 2 });
  });

  it("lets a tall card scroll before the strip moves, and the strip move once the card is at its end", () => {
    const { root, at } = swipeHome();
    const cell = root.querySelector<HTMLElement>('[data-layered-cell="learner"]')!;
    cell.style.overflowY = "auto";
    Object.defineProperty(cell, "scrollHeight", { configurable: true, value: 1500 });
    Object.defineProperty(cell, "clientHeight", { configurable: true, value: 900 });
    const button = within(cell).getByRole("button", { name: "Open Learner" });
    swipe(button, [450, 700], [450, 400], 300);
    expect(cell.scrollTop).toBe(300);
    expect(at()).toEqual({ x: 0, y: 0 });
    frames(2000);
    cell.scrollTop = 600;
    swipe(button, [450, 700], [450, 400], 100);
    frames(400);
    expect(cell.scrollTop).toBe(600);
    expect(at()).toEqual({ x: 0, y: 1 });
  });

  it("swallows the click a swipe ends in, but not a tap", () => {
    const { root } = swipeHome();
    const button = within(root.querySelector<HTMLElement>('[data-layered-cell="learner"]')!).getByRole("button", { name: "Open Learner" });
    swipe(button, [600, 450], [300, 450], 100);
    fireEvent.click(button);
    expect(openedPane()).toBeNull();
    frames(600);
    fireEvent.pointerDown(button, { pointerId: 2, pointerType: "touch", clientX: 300, clientY: 300 });
    fireEvent.pointerUp(button, { pointerId: 2, pointerType: "touch", clientX: 302, clientY: 301 });
    fireEvent.click(button);
    expect(openedPane()).toBe(pane(root, "learner"));
  });

  it("leaves mouse drags alone, hands a second finger to the pinch zoom and steps one cell per wheel gesture", () => {
    const { root, at } = swipeHome();
    swipe(root, [600, 450], [100, 450], 100, { pointerType: "mouse" });
    frames(400);
    expect(at()).toEqual({ x: 0, y: 0 });
    swipe(root, [600, 450], [400, 450], 100, { hold: true });
    fireEvent.pointerDown(root, { pointerId: 2, pointerType: "touch", clientX: 200, clientY: 200 });
    frames(400);
    expect(at()).toEqual({ x: 0, y: 0 });
    fireEvent.pointerUp(root, { pointerId: 1, pointerType: "touch", clientX: 400, clientY: 450 });
    frames(400);
    expect(at()).toEqual({ x: 0, y: 0 });
    for (let tick = 0; tick < 6; tick += 1) {
      fireEvent.wheel(root, { deltaY: 30 });
      act(() => void vi.advanceTimersByTime(40));
    }
    frames(400);
    expect(at()).toEqual({ x: 0, y: 1 });
    fireEvent.wheel(root, { deltaY: 100, shiftKey: true });
    frames(400);
    expect(at()).toEqual({ x: 1, y: 1 });
    fireEvent.wheel(root, { deltaY: -100, ctrlKey: true });
    frames(400);
    expect(at()).toEqual({ x: 1, y: 1 });
  });

  it("starts a new gesture with every new primary touch, even when the last one never told it was lifted", () => {
    const { root, at } = swipeHome();
    swipe(root, [600, 450], [400, 450], 100, { hold: true });
    const at0 = { clientX: 600, clientY: 450 };
    fireEvent.pointerDown(root, { pointerId: 7, pointerType: "touch", isPrimary: true, ...at0 });
    for (let step = 1; step <= 10; step += 1) {
      act(() => void vi.advanceTimersByTime(10));
      fireEvent.pointerMove(root, { pointerId: 7, pointerType: "touch", isPrimary: true, clientX: 600 - step * 30, clientY: 450 });
    }
    fireEvent.pointerUp(root, { pointerId: 7, pointerType: "touch", isPrimary: true, clientX: 300, clientY: 450 });
    frames(400);
    expect(at()).toEqual({ x: 1, y: 0 });
  });

  /** 💡️ The neighbour hints shown: direction, page and accessible name, in DOM order. */
  const hints = (root: HTMLElement) => [...root.querySelectorAll<HTMLButtonElement>("[data-layered-neighbour]")].map((hint) => [hint.dataset.layeredNeighbour, hint.dataset.pane, hint.getAttribute("aria-label"), hint.textContent?.trim()]);

  it("names the page that lies behind each edge of the view, across an edge the page of the far side", () => {
    const { root } = swipeHome();
    expect(hints(root), "on the wrapping strip every edge has a page behind it").toEqual([
      ["up", "badges", "Go up to Badges", "Badges"],
      ["left", "intro", "Go left to Intro", "Intro"],
      ["right", "physics", "Go right to Physics", "Physics"],
      ["down", "heating", "Go down to Heating", "Heating"],
    ]);
    swipe(root, [450, 600], [450, 300], 100);
    frames(400);
    swipe(root, [600, 450], [300, 450], 100);
    frames(400);
    expect(hints(root).map(([direction, page]) => [direction, page])).toEqual([
      ["up", "physics"],
      ["left", "heating"],
      ["right", "cooling"],
      ["down", "demand"],
    ]);
    for (const hint of root.querySelectorAll<HTMLElement>("[data-layered-neighbour]")) expect(hint.tagName).toBe("BUTTON");
  });

  it("goes across an edge by a hint too, the far page coming in on the hint's side", () => {
    const { root, at } = swipeHome();
    fireEvent.click(screen.getByRole("button", { name: "Go up to Badges" }));
    frames(100);
    expect(pane(root, "badges").style.transform).toBe("translate(0%, -300%)");
    expect(at().y).toBeLessThan(0);
    frames(400);
    expect(at()).toEqual({ x: 0, y: 2 });
    expect(pane(root, "badges").style.transform).toBe("");
  });

  it("goes to the page a hint names, fades the hints out while the strip moves and names the new neighbours at rest", () => {
    const { root, at } = swipeHome();
    fireEvent.click(screen.getByRole("button", { name: "Go down to Heating" }));
    frames(100);
    const moving = [...root.querySelectorAll<HTMLElement>("[data-layered-neighbour]")];
    expect(moving.length).toBeGreaterThan(0);
    for (const hint of moving) {
      expect(hint.className.split(" ")).toEqual(expect.arrayContaining(["pointer-events-none", "opacity-0"]));
      expect([hint.getAttribute("aria-hidden"), hint.tabIndex]).toEqual(["true", -1]);
    }
    frames(400);
    expect(at()).toEqual({ x: 0, y: 1 });
    expect(hints(root).map(([direction, page]) => [direction, page])).toEqual([
      ["up", "learner"],
      ["left", "cooling"],
      ["right", "board"],
      ["down", "badges"],
    ]);
    for (const hint of root.querySelectorAll<HTMLElement>("[data-layered-neighbour]")) expect([hint.className.includes("opacity-0"), hint.getAttribute("aria-hidden")]).toEqual([false, null]);
  });

  it("keeps the cards and the hints flush with the app's chrome at the top and bottom, and shows no hint over an opened page or in strip mode", () => {
    const { root, unmount } = swipeHome({ insets: { top: "3.5rem", bottom: "5.5rem" } });
    const cell = root.querySelector<HTMLElement>('[data-layered-cell="learner"]')!;
    expect([cell.style.paddingTop, cell.style.paddingBottom]).toEqual(["calc(28px + 3.5rem)", "calc(28px + 5.5rem)"]);
    expect(root.querySelector<HTMLElement>('[data-layered-neighbour="down"]')!.style.bottom).toBe("5.5rem");
    swipe(root, [450, 600], [450, 300], 100);
    frames(600);
    expect(root.querySelector<HTMLElement>('[data-layered-neighbour="up"]')!.style.top).toBe("3.5rem");
    fireEvent.click(screen.getByRole("button", { name: "Open Heating" }));
    frames(600);
    expect(root.querySelectorAll("[data-layered-neighbour]")).toHaveLength(0);
    unmount();
    const strip = renderHome();
    expect(strip.root.querySelectorAll("[data-layered-neighbour]")).toHaveLength(0);
  });

  it("touches the page it rests on and warms the panes one swipe away within the budget", () => {
    const rendered: string[] = [];
    const { root, at } = swipeHome({ lifecycle: { ...LATER, budget: 3 } }, rendered);
    expect(new Set(rendered), "the neighbours on the wrapping strip, in pane order, within the budget").toEqual(new Set(["learner", "physics", "intro"]));
    swipe(root, [450, 600], [450, 300], 100);
    frames(400);
    expect(at()).toEqual({ x: 0, y: 1 });
    expect(root.querySelector('[data-layered-pane="heating"] [data-page]')).not.toBeNull();
    expect(root.querySelectorAll("[data-layered-pane] [data-page]")).toHaveLength(3);
  });

  it("opens a page full size without cards or glass and lets it scroll natively, and returns to its cell", () => {
    const { root, at } = swipeHome();
    swipe(root, [600, 450], [300, 450], 100);
    frames(600);
    fireEvent.click(screen.getByRole("button", { name: "Open Physics" }));
    frames(600);
    expect(screen.getByRole("region", { name: "Physics" })).toBe(pane(root, "physics"));
    expect(root.querySelector("[data-layered-overlay]")).toBeNull();
    expect(root.querySelectorAll("[data-layered-veil]")).toHaveLength(0);
    expect(root.style.touchAction).toBe("");
    swipe(root, [600, 450], [100, 450], 100);
    frames(400);
    expect(at()).toEqual({ x: 1, y: 0 });
    fireEvent.click(screen.getByRole("button", { name: "Overview" }));
    expect(root.style.touchAction).toBe("pinch-zoom");
    expect(at()).toEqual({ x: 1, y: 0 });
  });
});
// #endregion 🥞️LayeredOverviewBehaviour
