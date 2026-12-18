import { reactHostPort } from "@semio-tech/ui/elements/Ports/react";
import { useShellScopeOptional } from "@semio-tech/ui/elements/ShellScope";
import { elementIdSelector } from "@semio-tech/ui/elements/ElementId";
import type { IntroductionPlacement } from "@semio-tech/framework-onboarding/declaration";
import { ephemeralMap } from "@semio-tech/framework-transient";
import chromeParityConstants from "../../../🧬️schema/📐️chrome-parity-constants/🧮️values.json";
import coachmarkConstants from "../../../🧬️schema/💬️introduction-coachmark/🧮️values.json";

export type IntroductionRect = { readonly top: number; readonly left: number; readonly width: number; readonly height: number };

/** 🎓️ Converts a viewport (getBoundingClientRect) box into coordinates local to `host`. */
export function introductionRectRelativeToHost(rect: IntroductionRect, hostRect: IntroductionRect): IntroductionRect {
  return { top: rect.top - hostRect.top, left: rect.left - hostRect.left, width: rect.width, height: rect.height };
}

/** 📍️ Viewport-pixel point → host-local point for absolute overlays inside a transformed shell. */
export function introductionPointRelativeToHost(point: { readonly x: number; readonly y: number }, hostRect: IntroductionRect): { readonly x: number; readonly y: number } {
  return { x: point.x - hostRect.left, y: point.y - hostRect.top };
}

/** ⚓️ Live-tracks the union DOM rect of an introduction step's `introduce` element(s) (via
 * {@link elementIdSelector}), stamping every match `data-introduced="true"` (pulsing the introduced border, see
 * `framework/ui/styling/js/🎨️ui.css`) for as long as they stay attached — cleared on unmount/selector change. A kind-level
 * window id that aliases every open instance (Top + Perspective) therefore pulses and anchors against the
 * union of all matches, not only the first. Waits for the element(s) to mount (a folded panel/utility bar the
 * shell is in the middle of revealing) instead of failing closed; a `null` selector or a never-found element
 * both resolve to `null`, which the caller treats as a `Screen`-style full veil. A `MutationObserver` on the
 * document re-attempts attachment on every DOM change until at least one mounts, then keeps observing so
 * late-arriving aliases (extra window instances) join the pulse set. */
export function useIntroductionAnchorRect(selector: string | null): IntroductionRect | null {
  const [rect, setRect] = reactHostPort.useState<IntroductionRect | null>(null);
  const shellScope = useShellScopeOptional();

  reactHostPort.useEffect(() => {
    if (!selector) {
      setRect(null);
      return;
    }
    const getSearchRoot = (): ParentNode | null => {
      if (shellScope) return shellScope.rootRef.current;
      return document;
    };
    const observeRoot: globalThis.Node = shellScope?.rootRef.current ?? document.body;
    let elements: Element[] = [];
    let resizeObserver: ResizeObserver | null = null;
    let reportedUnresolved = false;

    const unionRect = (matches: readonly Element[]): IntroductionRect | null => {
      if (matches.length === 0) return null;
      let top = Infinity;
      let left = Infinity;
      let right = -Infinity;
      let bottom = -Infinity;
      for (const match of matches) {
        const box = match.getBoundingClientRect();
        top = Math.min(top, box.top);
        left = Math.min(left, box.left);
        right = Math.max(right, box.right);
        bottom = Math.max(bottom, box.bottom);
      }
      return { top, left, width: right - left, height: bottom - top };
    };
    const measure = () => {
      const next = unionRect(elements);
      if (next) setRect(next);
    };
    const attach = () => {
      const searchRoot = getSearchRoot();
      if (!searchRoot) {
        if (elements.length > 0) {
          elements.forEach((el) => el.removeAttribute("data-introduced"));
          elements = [];
          resizeObserver?.disconnect();
          resizeObserver = null;
        }
        if (!reportedUnresolved) {
          reportedUnresolved = true;
          setRect(null);
        }
        return;
      }
      const candidates = [...searchRoot.querySelectorAll(selector)];
      if (candidates.length === 0) {
        if (elements.length > 0) {
          elements.forEach((el) => el.removeAttribute("data-introduced"));
          elements = [];
          resizeObserver?.disconnect();
          resizeObserver = null;
        }
        if (!reportedUnresolved) {
          reportedUnresolved = true;
          setRect(null);
        }
        return;
      }
      const same = candidates.length === elements.length && candidates.every((candidate, index) => candidate === elements[index]);
      if (same) return;
      const previous = new Set(elements);
      const next = new Set(candidates);
      previous.forEach((el) => {
        if (!next.has(el)) el.removeAttribute("data-introduced");
      });
      candidates.forEach((el) => el.setAttribute("data-introduced", "true"));
      elements = candidates;
      resizeObserver?.disconnect();
      resizeObserver = new ResizeObserver(measure);
      candidates.forEach((el) => resizeObserver?.observe(el));
      measure();
    };

    attach();
    const mutationObserver = new MutationObserver(attach);
    mutationObserver.observe(observeRoot, { childList: true, subtree: true });
    const onResize = () => measure();
    window.addEventListener("resize", onResize);
    return () => {
      elements.forEach((el) => el.removeAttribute("data-introduced"));
      resizeObserver?.disconnect();
      mutationObserver.disconnect();
      window.removeEventListener("resize", onResize);
      setRect(null);
    };
  }, [selector, shellScope]);

  return rect;
}

/** 🧱️ Whether `element` forms a stacking context that traps the z-index of its descendants; an ancestor already raised as elevation path counts, since that raise made it one. A raised unit inside such an ancestor (a card inside the overlay of a layered overview) would stay under the veil whatever its own z-index, so {@link useIntroductionElevation} stamps every such ancestor `data-introduction-elevation-path`; the styling raises it and veils its other content.
 * @see https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_positioned_layout/Stacking_context */
function formsStackingContext(element: Element): boolean {
  if (element.hasAttribute("data-introduction-elevation-path")) return true;
  const style = getComputedStyle(element);
  const set = (value: string | undefined, none = "none"): boolean => value !== undefined && value !== "" && value !== none;
  return (set(style.zIndex, "auto") && set(style.position, "static")) || style.position === "fixed" || style.position === "sticky" || set(style.transform) || set(style.filter) || set(style.perspective) || style.isolation === "isolate" || (set(style.opacity, "1") && Number(style.opacity) < 1) || set(style.mixBlendMode, "normal") || /layout|paint|strict|content/u.test(style.contain ?? "") || /transform|opacity|filter/u.test(style.willChange ?? "") || set(style.backdropFilter);
}

/** 🔝️ Elevates the chrome unit containing each of `ids` above the single fullscreen introduction
 * veil, by stamping `data-introduction-elevated` (see `framework/ui/styling/js/🎨️ui.css`) on its nearest
 * `[data-slot="mode-dock-stack"]` (the whole window frame: tab chips, controls and body) or else its
 * nearest `[data-elevation-root]` ancestor — the panel/window/navbar/footer that owns a real, root-level
 * stacking context (a deeply-nested target such as a tree row can't be raised on its own; CSS stacking
 * contexts trap it inside its panel/window regardless of its own z-index). An id with no enclosing
 * chrome unit elevates itself directly, gaining `position: relative` as a fallback if it was
 * `static` (restored on cleanup). Every DOM match of an id is elevated — a window-kind id aliased onto
 * every open instance (Top + Perspective via `data-element-alias`) therefore raises all of them, not
 * only the first `querySelector` hit. Waits for each id to mount (a folded utility bar/panel the shell is
 * still revealing) via the same `MutationObserver` re-attach pattern as `useIntroductionAnchorRect`, and
 * returns the ids that currently resolved so the caller can tell "still waiting" from "revealed" per id
 * (e.g. to decide whether the veil should block pointer events yet). All stamps and fallback positioning
 * are undone on id-list change and unmount. */
export function useIntroductionElevation(ids: readonly string[]): ReadonlySet<string> {
  const [resolved, setResolved] = reactHostPort.useState<ReadonlySet<string>>(() => new Set());
  const shellScope = useShellScopeOptional();

  reactHostPort.useEffect(() => {
    if (ids.length === 0) {
      setResolved(new Set());
      return;
    }
    const getSearchRoot = (): ParentNode | null => {
      if (shellScope) return shellScope.rootRef.current;
      return document;
    };
    const observeRoot: globalThis.Node = shellScope?.rootRef.current ?? document.body;
    let stampedRoots = new Set<Element>();
    let stampedPath = new Set<Element>();
    let stampedVeiled = new Set<Element>();
    const positionedByUs = new Set<Element>();

    const resolve = () => {
      const searchRoot = getSearchRoot();
      if (!searchRoot) return;
      const nextResolved = new Set<string>();
      const wantedRoots = new Set<Element>();
      for (const id of ids) {
        const targets = searchRoot.querySelectorAll(elementIdSelector(id));
        if (targets.length === 0) continue;
        nextResolved.add(id);
        targets.forEach((target) => wantedRoots.add(target.closest('[data-slot="mode-dock-stack"]') ?? target.closest("[data-elevation-root]") ?? target));
      }
      stampedRoots.forEach((root) => {
        if (wantedRoots.has(root)) return;
        root.removeAttribute("data-introduction-elevated");
        if (positionedByUs.has(root)) {
          (root as HTMLElement).style.position = "";
          positionedByUs.delete(root);
        }
      });
      wantedRoots.forEach((root) => {
        root.setAttribute("data-introduction-elevated", "true");
        if (!positionedByUs.has(root) && getComputedStyle(root as Element).position === "static") {
          (root as HTMLElement).style.position = "relative";
          positionedByUs.add(root);
        }
      });
      stampedRoots = wantedRoots;
      const wantedPath = new Set<Element>();
      wantedRoots.forEach((root) => {
        for (let ancestor = root.parentElement; ancestor !== null && ancestor !== document.body && ancestor !== searchRoot; ancestor = ancestor.parentElement) if (!wantedRoots.has(ancestor) && formsStackingContext(ancestor)) wantedPath.add(ancestor);
      });
      stampedPath.forEach((ancestor) => {
        if (wantedPath.has(ancestor)) return;
        ancestor.removeAttribute("data-introduction-elevation-path");
        if (positionedByUs.has(ancestor)) {
          (ancestor as HTMLElement).style.position = "";
          positionedByUs.delete(ancestor);
        }
      });
      wantedPath.forEach((ancestor) => {
        if (!positionedByUs.has(ancestor) && getComputedStyle(ancestor).position === "static") {
          (ancestor as HTMLElement).style.position = "relative";
          positionedByUs.add(ancestor);
        }
        ancestor.setAttribute("data-introduction-elevation-path", "true");
      });
      stampedPath = wantedPath;
      const wantedVeiled = new Set<Element>();
      const veilBeside = (parent: Element): void => {
        for (const child of parent.children) {
          if (wantedRoots.has(child) || child.getAttribute("data-slot")?.startsWith("introduction") === true) continue;
          if ([...wantedRoots].some((root) => child.contains(root)) || getComputedStyle(child).display === "contents") veilBeside(child);
          else wantedVeiled.add(child);
        }
      };
      const outermost = [...wantedPath].filter((ancestor) => ![...wantedPath].some((other) => other !== ancestor && other.contains(ancestor)));
      outermost.forEach(veilBeside);
      stampedVeiled.forEach((element) => { if (!wantedVeiled.has(element)) element.removeAttribute("data-introduction-veiled"); });
      wantedVeiled.forEach((element) => element.setAttribute("data-introduction-veiled", "true"));
      stampedVeiled = wantedVeiled;
      setResolved((prev) => (prev.size === nextResolved.size && [...nextResolved].every((id) => prev.has(id)) ? prev : nextResolved));
    };

    resolve();
    const mutationObserver = new MutationObserver(resolve);
    mutationObserver.observe(observeRoot, { childList: true, subtree: true });
    return () => {
      mutationObserver.disconnect();
      stampedRoots.forEach((root) => {
        root.removeAttribute("data-introduction-elevated");
        if (positionedByUs.has(root)) (root as HTMLElement).style.position = "";
      });
      stampedPath.forEach((ancestor) => {
        ancestor.removeAttribute("data-introduction-elevation-path");
        if (positionedByUs.has(ancestor)) (ancestor as HTMLElement).style.position = "";
      });
      stampedVeiled.forEach((element) => element.removeAttribute("data-introduction-veiled"));
      setResolved(new Set());
    };
  }, [ids, shellScope]);

  return resolved;
}

export type IntroductionInfoBoxPosition = { readonly top: number; readonly left: number };

/** 📏️ The distance between the info box and the element it points at, and its inset from the viewport edge: none, the box docks flush so its border is the target's (and the viewport's) one shared line. */
export const INTRODUCTION_INFO_BOX_GAP_PX: number = chromeParityConstants.introduction.infoBoxGapPx;

/** 🧲️ How far (px) the info box reaches to dock onto a border line beneath it, from the schema shared with the wgpu chrome. */
export const INTRODUCTION_DOCK_REACH_PX: number = chromeParityConstants.introduction.dockReachPx;

/** 🌬️ How far (px) the info box may slide to keep its own lines clear of the chips beneath, from the schema shared with the wgpu chrome. */
export const INTRODUCTION_CLEAR_RANGE_PX: number = chromeParityConstants.introduction.clearRangePx;

/** 📝️ Splits an introduction step body into visual paragraphs on blank lines so each
 * paragraph can emphasize independently on hover. */
export function splitIntroductionBodyParagraphs(body: string): readonly string[] {
  return body
    .split(/\n\n+/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph.length > 0);
}

/** 🧲️ Clamps an introduction info box to the viewport. Authored placement and direct
 * manipulation both use the zero {@link INTRODUCTION_INFO_BOX_GAP_PX} so every outer edge can meet the corresponding viewport border; a caller may still pass an inset. */
export function clampIntroductionInfoBoxPosition(
  position: IntroductionInfoBoxPosition,
  boxSize: { readonly width: number; readonly height: number },
  viewport: { readonly width: number; readonly height: number },
  inset: number,
): IntroductionInfoBoxPosition {
  return {
    top: Math.min(Math.max(position.top, inset), Math.max(inset, viewport.height - boxSize.height - inset)),
    left: Math.min(Math.max(position.left, inset), Math.max(inset, viewport.width - boxSize.width - inset)),
  };
}

/** 🧲️ Docks the info box flush onto the border lines beneath it: per axis, the box edge (start or end) closest to a line within `reach` px moves onto that line, then the opposite edge, when another line lies within `reach` of it, is stretched or shrunk onto that line too, so the box shares both seams with the cards or chips under it instead of floating a few pixels off. An axis with no line within reach stays as it is. */
export function dockIntroductionInfoBox(
  position: IntroductionInfoBoxPosition,
  boxSize: { readonly width: number; readonly height: number },
  lines: { readonly xs: readonly number[]; readonly ys: readonly number[] },
  reach: number,
): IntroductionInfoBoxPosition & { readonly width: number; readonly height: number } {
  const dock = (start: number, size: number, candidates: readonly number[]): { start: number; size: number } => {
    let best = 0;
    let bestDistance = reach + 1;
    let fromEnd = false;
    for (const line of candidates) {
      for (const [delta, end] of [[line - start, false], [line - (start + size), true]] as const) {
        if (Math.abs(delta) < bestDistance) {
          best = delta;
          bestDistance = Math.abs(delta);
          fromEnd = end;
        }
      }
    }
    if (bestDistance > reach) return { start, size };
    const fixed = fromEnd ? start + size + best : start + best;
    const free = fromEnd ? start + best : start + size + best;
    let opposite = free;
    let oppositeDistance = reach + 1;
    let oppositeInner = false;
    for (const line of candidates) {
      if (!(fromEnd ? line < fixed : line > fixed)) continue;
      const distance = Math.abs(line - free);
      const inner = fromEnd ? line >= free : line <= free;
      if (distance <= reach && (distance < oppositeDistance || (inner && !oppositeInner)) && (inner || !oppositeInner)) {
        opposite = line;
        oppositeDistance = distance;
        oppositeInner = inner;
      }
    }
    const far = oppositeDistance <= reach ? opposite : free;
    return fromEnd ? { start: far, size: fixed - far } : { start: fixed, size: far - fixed };
  };
  const y = dock(position.top, boxSize.height, lines.ys);
  const x = dock(position.left, boxSize.width, lines.xs);
  return { top: y.start, left: x.start, width: x.size, height: y.size };
}

/** 🌬️ Slides the docked info box by the smallest offset (within `range` px per axis) that leaves none of its own border lines (`own`, relative to the box origin) a near miss of a line beneath it: a line pair closer than `reach` but not coincident reads as a double line, so every such pair costs its shortfall while a coincident pair (within half a pixel) costs nothing. Ties keep the smaller move. */
export function clearIntroductionInfoBoxNearMisses(
  position: IntroductionInfoBoxPosition,
  own: { readonly xs: readonly number[]; readonly ys: readonly number[] },
  lines: { readonly xs: readonly number[]; readonly ys: readonly number[] },
  reach: number,
  range: number,
): IntroductionInfoBoxPosition {
  const cost = (origin: number, ownLines: readonly number[], others: readonly number[]): number => {
    let total = 0;
    for (const line of ownLines) {
      for (const other of others) {
        const distance = Math.abs(origin + line - other);
        if (distance >= 0.5 && distance < reach) total += reach - distance;
      }
    }
    return total;
  };
  const best = (start: number, ownLines: readonly number[], others: readonly number[]): number => {
    let winner = start;
    let winnerCost = cost(start, ownLines, others);
    for (let step = 1; step <= range && winnerCost > 0; step++) {
      for (const candidate of [start - step, start + step]) {
        const candidateCost = cost(candidate, ownLines, others);
        if (candidateCost < winnerCost) {
          winner = candidate;
          winnerCost = candidateCost;
        }
      }
    }
    return winner;
  };
  return { top: best(position.top, own.ys, lines.ys), left: best(position.left, own.xs, lines.xs) };
}

/** 🍱️ Where the info box sits relative to its anchor. `auto` picks the side with the most free
 * viewport space; `center` (and any anchor-less step) centers the box in the viewport.
 *
 * 🧲️ EVERY branch clamps, the centered one included: centering a box that is wider or taller than the
 * measured viewport puts its top-left OUTSIDE the viewport, and the box carries the tour's only
 * dismissal controls. Measured on a 1440×900 boot of the puzzle3d welcome step: box at
 * `[-80, -78, 422, 108]`, its `ui.introduction.skip` control at `[287, -78, 55, 31]` — centre above the
 * top edge, `document.elementFromPoint` `null`, so neither a user nor an actionability-checked click can
 * reach Skip or Next while the step's veil holds `pointer-events: auto` over the whole application
 * (26/09/02/PUZZLE-3D-END-TO-END wave B49 §1; B47 §5.1 saw the same scrim eat every press). */
export function resolveIntroductionPlacement(
  placement: IntroductionPlacement,
  anchorRect: IntroductionRect | null,
  boxSize: { readonly width: number; readonly height: number },
  viewport: { readonly width: number; readonly height: number },
): IntroductionInfoBoxPosition {
  const gap = INTRODUCTION_INFO_BOX_GAP_PX;
  const clamp = (position: IntroductionInfoBoxPosition) => clampIntroductionInfoBoxPosition(position, boxSize, viewport, gap);
  const centered = clamp({ top: (viewport.height - boxSize.height) / 2, left: (viewport.width - boxSize.width) / 2 });
  if (!anchorRect || placement === "center") return centered;

  const space = {
    top: anchorRect.top,
    bottom: viewport.height - (anchorRect.top + anchorRect.height),
    left: anchorRect.left,
    right: viewport.width - (anchorRect.left + anchorRect.width),
  } as const;
  const side = placement === "auto" ? (Object.keys(space) as (keyof typeof space)[]).sort((a, b) => space[b] - space[a])[0] : placement;

  switch (side) {
    case "top":
      return clamp({ top: anchorRect.top - boxSize.height - gap, left: anchorRect.left + anchorRect.width / 2 - boxSize.width / 2 });
    case "bottom":
      return clamp({ top: anchorRect.top + anchorRect.height + gap, left: anchorRect.left + anchorRect.width / 2 - boxSize.width / 2 });
    case "left":
      return clamp({ top: anchorRect.top + anchorRect.height / 2 - boxSize.height / 2, left: anchorRect.left - boxSize.width - gap });
    case "right":
      return clamp({ top: anchorRect.top + anchorRect.height / 2 - boxSize.height / 2, left: anchorRect.left + anchorRect.width + gap });
    default:
      return centered;
  }
}

/** 🏷️ What a surface resolver returns for `IntroductionPoint.Entity`/`Curve`/`Domain`: a viewport
 * pixel anchor plus whatever richer geometry the surface can offer — `rect` for offset-within-bounds and
 * domain-to-track mapping, `polyline` (viewport px) for arc-length curve targeting, `domain` for mapping
 * a value onto `rect`. `visible: false` means "found but not currently resolvable" (off-camera, hidden,
 * zero-length geometry) — callers treat that exactly like `null`, never as an error. */
export type IntroductionResolvedGeometry = {
  readonly point: { readonly x: number; readonly y: number };
  readonly rect?: { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
  readonly polyline?: readonly { readonly x: number; readonly y: number }[];
  readonly domain?: { readonly min: number; readonly max: number; readonly axis: "x" | "y" };
  readonly visible: boolean;
};

/** 🧭️ A surface's live-camera/live-entity capabilities for demonstration targeting, registered per
 * window element id by the surface that owns the data (a react-three-fiber `useThree` bridge, a WASM
 * canvas session, a DOM-rendered host). Every method may be omitted — a surface implements only the point
 * kinds it can genuinely resolve. All three are called every animation frame; implementations must be
 * cheap (cache parsed JSON keyed by the source string's identity, never re-parse a whole fixture per
 * frame). */
export type IntroductionSurfaceResolver = {
  /** 🧊️ 3D world position → viewport pixel through the surface's live camera. */
  readonly scenePoint?: (position: readonly [number, number, number]) => { readonly x: number; readonly y: number; readonly visible: boolean } | null;
  /** 🗺️ 2D world (camera x/y/zoom) position → viewport pixel. */
  readonly canvasPoint?: (x: number, y: number) => { readonly x: number; readonly y: number; readonly visible: boolean } | null;
  /** 🔎️ A live entity by domain + id (`"*"` = any representative) → its resolved geometry. */
  readonly entity?: (domain: string, entity: string) => IntroductionResolvedGeometry | null;
};

export const introductionSurfaceResolvers = ephemeralMap<string, IntroductionSurfaceResolver>("framework.modules.ui.packages.typescript.targets.react.index.tsx.introductionSurfaceResolvers");

/** 🏹️ Registers the demonstration-targeting resolver for the surface shown by window element
 * `windowId` — call from the window's own host component (has the live camera/session/DOM refs),
 * unregister on unmount via the returned disposer. Multiple concurrently open instances of the same
 * window kind (split panes) last-write-wins; acceptable for a single demonstration target. */
export function registerIntroductionSurfaceResolver(windowId: string, resolver: IntroductionSurfaceResolver): () => void {
  introductionSurfaceResolvers.set(windowId, resolver);
  return () => {
    if (introductionSurfaceResolvers.get(windowId) === resolver) introductionSurfaceResolvers.delete(windowId);
  };
}

/** 🎬️ Pure NDC (`[-1, 1]`, y-up) → viewport-pixel conversion shared by every 3D scene resolver. */
export function ndcToViewportPoint(ndc: { readonly x: number; readonly y: number }, rect: { readonly left: number; readonly top: number; readonly width: number; readonly height: number }): { readonly x: number; readonly y: number } {
  return { x: rect.left + ((ndc.x + 1) / 2) * rect.width, y: rect.top + ((1 - ndc.y) / 2) * rect.height };
}

/** 💬️ The coachmark geometry constants, from the schema the other targets read too. */
export const INTRODUCTION_COACHMARK: typeof coachmarkConstants = coachmarkConstants;

export type IntroductionCoachmarkSide = "bottom" | "top" | "right" | "left";

/** 💬️ Where a coachmark sits: `anchored` beside its target on `side` with an arrow `arrow` px along the facing edge, `sheet` pinned to the bottom of a phone with an arrow notch, `center` in the middle of the viewport. */
export type IntroductionCoachmarkPlacement = {
  readonly mode: "anchored" | "sheet" | "center";
  readonly side: IntroductionCoachmarkSide | null;
  readonly top: number;
  readonly left: number;
  readonly width: number;
  readonly maxHeight: number;
  readonly arrow: number | null;
};

const rectRight = (rect: IntroductionRect): number => rect.left + rect.width;
const rectBottom = (rect: IntroductionRect): number => rect.top + rect.height;

/** 🧮️ Whether two rectangles share area; rectangles that only touch do not. */
export function introductionRectsOverlap(a: IntroductionRect, b: IntroductionRect): boolean {
  return a.left < rectRight(b) && b.left < rectRight(a) && a.top < rectBottom(b) && b.top < rectBottom(a);
}

/** ➕️ A rectangle grown by `by` px on every side. */
export function growIntroductionRect(rect: IntroductionRect, by: number): IntroductionRect {
  return { top: rect.top - by, left: rect.left - by, width: rect.width + 2 * by, height: rect.height + 2 * by };
}

function unionIntroductionRects(rects: readonly IntroductionRect[]): IntroductionRect {
  const top = Math.min(...rects.map((rect) => rect.top));
  const left = Math.min(...rects.map((rect) => rect.left));
  return { top, left, width: Math.max(...rects.map(rectRight)) - left, height: Math.max(...rects.map(rectBottom)) - top };
}

/** 🔦️ The part of a target that matters: the target itself, or — when it is taller than {@link INTRODUCTION_COACHMARK}'s `tallTargetRatio` of the viewport — the union of its heading and its first row of controls (those starting within 8 px of the topmost one). Padded by `spotlightPadPx`. */
export function introductionSpotlightRect(target: IntroductionRect, viewportHeight: number, parts: { readonly heading: IntroductionRect | null; readonly controls: readonly IntroductionRect[] }): IntroductionRect {
  const { tallTargetRatio, spotlightPadPx } = INTRODUCTION_COACHMARK;
  if (target.height <= tallTargetRatio * viewportHeight) return growIntroductionRect(target, spotlightPadPx);
  const firstTop = Math.min(...parts.controls.map((rect) => rect.top));
  const firstRow = parts.controls.filter((rect) => rect.top <= firstTop + 8);
  const kept = [...(parts.heading === null ? [] : [parts.heading]), ...firstRow];
  const head = kept.length === 0 ? { ...target, height: tallTargetRatio * viewportHeight } : { ...unionIntroductionRects(kept), left: target.left, width: target.width };
  return growIntroductionRect({ ...head, top: target.top }, spotlightPadPx);
}

/** 💬️ Where the bubble of a step goes. Wide screens: the first of below, above, right, left of the (padded) spotlight where the whole bubble fits inside the viewport minus the margin without touching the spotlight or any `avoid` rectangle; when none fits, the side with the most room, with the bubble shrunk to it. Phones (`viewport.width` below `sheetBelowWidthPx`): a bottom sheet of at most `sheetMaxHeightRatio` of the height above `bottomInset` and, to leave the whole spotlight visible above it, no taller than what the spotlight leaves (never below `sheetMinHeightPx`), its arrow at the horizontal centre of the spotlight. No spotlight: centred, or a sheet of `welcomeSheetMaxHeightRatio` on phones. */
export function placeIntroductionCoachmark(input: {
  readonly viewport: { readonly width: number; readonly height: number };
  readonly box: { readonly width: number; readonly height: number };
  readonly spotlight: IntroductionRect | null;
  readonly avoid?: readonly IntroductionRect[];
  readonly bottomInset?: number;
  readonly topInset?: number;
}): IntroductionCoachmarkPlacement {
  const { viewport, spotlight } = input;
  const c = INTRODUCTION_COACHMARK;
  const phone = viewport.width < c.sheetBelowWidthPx;
  const bottomInset = input.bottomInset ?? 0;
  if (phone) {
    const ratio = spotlight === null ? c.welcomeSheetMaxHeightRatio : c.sheetMaxHeightRatio;
    const width = viewport.width - 2 * c.sheetMarginPx;
    const free = spotlight === null ? Infinity : viewport.height - bottomInset - (input.topInset ?? 0) - c.marginPx - spotlight.height - c.offsetPx - c.sheetMarginPx;
    const maxHeight = Math.min(ratio * viewport.height, Math.max(free, c.sheetMinHeightPx), viewport.height - bottomInset - 2 * c.sheetMarginPx);
    const height = Math.min(input.box.height, maxHeight);
    const left = c.sheetMarginPx;
    const arrow = spotlight === null ? null : Math.min(Math.max(spotlight.left + spotlight.width / 2 - left, c.arrowInsetPx), width - c.arrowInsetPx);
    return { mode: "sheet", side: null, top: viewport.height - bottomInset - c.sheetMarginPx - height, left, width, maxHeight, arrow };
  }
  const inner = { left: c.marginPx, top: c.marginPx, right: viewport.width - c.marginPx, bottom: viewport.height - c.marginPx };
  const width = Math.min(input.box.width, inner.right - inner.left);
  const maxHeight = Math.min(c.bodyMaxHeightRatio * viewport.height, inner.bottom - inner.top);
  const height = Math.min(input.box.height, maxHeight);
  const clampX = (left: number): number => Math.min(Math.max(left, inner.left), inner.right - width);
  const clampY = (top: number): number => Math.min(Math.max(top, inner.top), inner.bottom - height);
  if (spotlight === null) return { mode: "center", side: null, top: clampY((viewport.height - height) / 2), left: clampX((viewport.width - width) / 2), width, maxHeight, arrow: null };
  const reach = c.offsetPx;
  const room = { bottom: inner.bottom - rectBottom(spotlight) - reach, top: spotlight.top - reach - inner.top, right: inner.right - rectRight(spotlight) - reach, left: spotlight.left - reach - inner.left } as const;
  const at = (side: IntroductionCoachmarkSide, w: number, h: number): IntroductionCoachmarkPlacement => {
    const clampTo = (top: number, left: number): { top: number; left: number } => ({ top: Math.min(Math.max(top, inner.top), Math.max(inner.top, inner.bottom - h)), left: Math.min(Math.max(left, inner.left), Math.max(inner.left, inner.right - w)) });
    const midX = spotlight.left + spotlight.width / 2;
    const midY = spotlight.top + spotlight.height / 2;
    const { top, left } =
      side === "bottom" ? clampTo(rectBottom(spotlight) + reach, midX - w / 2)
      : side === "top" ? clampTo(spotlight.top - reach - h, midX - w / 2)
      : side === "right" ? clampTo(midY - h / 2, rectRight(spotlight) + reach)
      : clampTo(midY - h / 2, spotlight.left - reach - w);
    const vertical = side === "bottom" || side === "top";
    const arrow = Math.min(Math.max(vertical ? midX - left : midY - top, c.arrowInsetPx), (vertical ? w : h) - c.arrowInsetPx);
    return { mode: "anchored", side, top, left, width: w, maxHeight, arrow };
  };
  const obstacles = [spotlight, ...(input.avoid ?? [])];
  for (const side of ["bottom", "top", "right", "left"] as const) {
    const fits = side === "bottom" || side === "top" ? room[side] >= height : room[side] >= width;
    if (!fits) continue;
    const placed = at(side, width, height);
    const box = { top: placed.top, left: placed.left, width, height };
    if (!obstacles.some((obstacle) => introductionRectsOverlap(box, obstacle))) return placed;
  }
  const side = (Object.keys(room) as IntroductionCoachmarkSide[]).sort((a, b) => room[b] - room[a])[0]!;
  const vertical = side === "bottom" || side === "top";
  return at(side, vertical ? width : Math.max(0, Math.min(width, room[side])), vertical ? Math.max(0, Math.min(height, room[side])) : height);
}

/** 📜️ How far the page must move (positive: down the screen) so the spotlight sits entirely above the phone sheet that begins at `sheetTop` — its top staying below `topInset` plus a margin — or, when it cannot sit above both, with its top visible first. */
export function introductionSheetScrollDelta(spotlight: IntroductionRect, sheetTop: number, topInset: number): number {
  const { offsetPx, marginPx } = INTRODUCTION_COACHMARK;
  const wanted = sheetTop - offsetPx - rectBottom(spotlight);
  const floor = topInset + marginPx - spotlight.top;
  return Math.max(Math.min(0, wanted), floor);
}
