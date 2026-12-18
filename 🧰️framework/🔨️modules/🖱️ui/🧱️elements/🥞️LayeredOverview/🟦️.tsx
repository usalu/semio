import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { Surface, SurfaceScope } from "../🌈️Surface/🟦️.tsx";
import { useWindowContentDeadLineInset, windowContentDeadLineScrollClass } from "../🚧️WindowContentDeadLine/🟦️.tsx";
import { useCardInterlock } from "../🃏️CardStack/🟦️.tsx";
import { type LayeredDirection } from "../../🔨️modules/🥞️layered-overview-geometry/🟦️.ts";
import type { LayeredOverviewProps } from "./📋️types/🟦️.ts";
import { LayeredNeighbourHints } from "./💡️hints/🟦️.tsx";
import { usePanesState } from "./🔶️panes/🟦️.tsx";
import { useMoveState } from "./🔸️move/🟦️.tsx";
import { usePaneStylesState } from "./🟠️pane-styles/🟦️.tsx";
import { buildOverviewButton } from "./🟢️overview-button/🟦️.tsx";

export type { LayeredDirection };
// #endregion 👆️LayeredSwipe
/** 🥞️ A layered landing: every page on a strip of container-sized cells, ONE `ui-veil` glass above it whose `clip-path` punches a hole over the
 * revealed page, and the cards above the glass — in `strip` mode the app's card grid, fixed in the view and scrolling when the rows exceed it; in `swipe` mode a card layer of the strip's own
 * grid that moves with the strip, each card centred on its page and scrolling inside its cell when taller. It fills its positioned parent.
 * Hovering (mouse) the card's explore control, or keyboard-focusing the card, glides the strip to that page (500 ms, cubic); leaving that control or blurring the card
 * restores the pointer pan (12 % of the gap per 60 Hz frame, by elapsed time). Pressing the explore control with the pointer clears the glass over that page and fades every other card out
 * (its slot and hit target kept, so the pointer can move onto another card), tints the pressed card with the veil, so the page behind it is the only crisp surface, until the pointer is released or leaves; hovering and keyboard focus leave every card fully visible and the glass whole. In `swipe` mode a touch carries the strip along
 * the axis it takes first and settles it on the neighbouring cell (320 ms, cubic ease-out); past an edge the index wraps while the motion goes
 * on — the far page is shifted into the slot beside the view, and once the strip rests there the shift and the offset are undone in the same
 * frame — and the panes one swipe away are warmed. Opening a
 * card (or `#id`) shows its page full size as a focused region; Escape or the Overview button — the element's own, or the app's chrome closing the
 * controlled page — return focus to the card unless it lies in that chrome.
 * Transforms and veil are written imperatively in percent (no render per frame, no viewport reads, a rotated phone stays on its cell), and only
 * pages near the view keep placeholders. The pan, the glide and the settle are how the landing is read, so they run whatever the device says
 * about motion (`reducedMotion` `"never"`, the default): a Remote Desktop session reports reduced motion for everyone in it. An app that wants
 * the device's request honoured passes `"auto"`, one that wants stillness `"always"` — then nothing pans and a page is simply there.
 *
 * @see ../../🔨️modules/🥞️layered-overview-geometry/🟦️.ts — the pure geometry and lifecycle policy
 * @see ../🃏️OverviewCard/🟦️.tsx — the card the apps render
 * @see https://www.w3.org/WAI/ARIA/apg/practices/landmark-regions/ — the opened page is a labelled region */
export function LayeredOverview(props: LayeredOverviewProps): React.ReactElement {
  const { layoutRef, logicalRestingRef, targetRef, offsetRef, latest, stop, driveRef, paint, settleGhost, run, runningRef, aim, finishGhost, rootRef, interactive, swiping, opened, stripRef, repaint, veilRef, cardStripRef, cardElements, openedRef, revealedRef, pressedRef, setPressed, pressed, clearedId, cellList, sourceRef, setRevealSource, setRevealedId, touch, revealedId, setOwnOpened, deepLink, previousOpened, routing, container, mode, pan, reduced, ids, cells, panning, resting, live, lifecycle, warm, panes, paneAt, grid, windowBox, booted, posters, labels, registerContainer, markDirty, revealSource, renderCard, cellRefs } = usePanesState({ props });
  const { focusView, follow, requestOpen, moveTo, reveal, conceal, press, release, cardCallback, close, stripCallback, veilCallback, cardStripCallback } = useMoveState({ layoutRef, logicalRestingRef, targetRef, offsetRef, latest, stop, driveRef, paint, settleGhost, run, runningRef, aim, finishGhost, rootRef, interactive, swiping, opened, stripRef, repaint, veilRef, cardStripRef, cardElements, openedRef, revealedRef, pressedRef, setPressed, pressed, cellList, sourceRef, setRevealSource, setRevealedId, touch, props, revealedId, setOwnOpened, deepLink });
  const { restedOn, stripStyle, paneView, cellStyles, cardHost, neighbours, insets, goTo, chrome } = usePaneStylesState({ previousOpened, opened, openedRef, interactive, routing, deepLink, latest, revealedRef, setRevealedId, sourceRef, setRevealSource, finishGhost, focusView, container, rootRef, cardElements, props, revealedId, touch, repaint, mode, pan, reduced, stop, targetRef, paint, follow, cellList, ids, aim, driveRef, cells, requestOpen, panning, swiping, resting, live, lifecycle, warm, panes, paneAt, moveTo, grid, windowBox, booted, posters, labels, registerContainer, markDirty, revealSource, reveal, conceal, press, release, clearedId, cardCallback, renderCard });
  const { overviewButton } = buildOverviewButton({ interactive, opened, labels, close });
  const [overlayElement, setOverlayElement] = React.useState<HTMLElement | null>(null);
  const overlayRef = React.useRef<HTMLElement | null>(null);
  useWindowContentDeadLineInset(overlayRef);
  const overlayCallback = React.useCallback((node: HTMLDivElement | null) => { overlayRef.current = node; setOverlayElement(node); if (swiping) cardStripCallback(node); }, [swiping, cardStripCallback]);
  useCardInterlock(swiping ? null : overlayElement);
  return (
    <Surface
      ref={rootRef}
      data-layered-overview=""
      data-interactive={interactive ? "" : undefined}
      data-mode={mode}
      data-layered-resting={restedOn.current ?? undefined}
      data-pan={panning ? "pointer" : "none"}
      className="relative h-full w-full overflow-clip text-foreground"
      style={swiping && opened === null ? { touchAction: "pinch-zoom" } : undefined}
    >
      {overviewButton}
      <div ref={stripCallback} data-layered-strip="" data-layered-backdrop={opened === null ? "" : undefined} className="grid" style={stripStyle}>
        {panes.map(paneView)}
      </div>
      {opened === null ? (
        <>
          <div ref={veilCallback} data-layered-veil="" data-level="dialog" className="ui-veil pointer-events-none absolute inset-0 z-30" />
          <div ref={overlayCallback} data-layered-overlay="" data-slot={swiping ? undefined : "scroll-area"} data-card-grid={swiping ? undefined : ""} role="group" aria-label={labels.grid} tabIndex={interactive ? -1 : undefined} inert={!interactive} className={swiping ? "pointer-events-none absolute left-0 top-0 z-[31] grid outline-none" : cn("pointer-events-auto absolute inset-0 z-[31] overflow-x-hidden overflow-y-auto outline-none", windowContentDeadLineScrollClass, props.overlayClassName)} style={swiping ? stripStyle : props.overlayStyle}>
            <SurfaceScope level="dialog">
              {swiping || props.header === undefined ? null : <div data-layered-overlay-header="" className={props.headerClassName}>{props.header}</div>}
              {panes.map((pane) => cardHost(pane, swiping ? { onCell: cellRefs.get(pane.id), style: cellStyles.get(pane.id) } : null))}
            </SurfaceScope>
          </div>
          {swiping ? <LayeredNeighbourHints neighbours={neighbours} moving={resting === null} insets={insets} label={labels.neighbour} onGo={goTo} /> : null}
        </>
      ) : null}
      {chrome}
    </Surface>
  );
}
