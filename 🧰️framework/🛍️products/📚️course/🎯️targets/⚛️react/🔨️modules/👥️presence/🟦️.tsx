/** 👥️ Shared presence, cursors and what the others think (design §15–§17): every learner sees who else is online and
 * where, the pointers, keyboard focus and drags of the learners on the same page — on the home page also inside every
 * page behind the cards — and, in a quiz, the draft answers of everyone thinking along.
 *
 * Presence sockets of the proctor carry it — ephemeral shared state, never persisted, one socket per room kind: the
 * course's roster room with each learner's {@link PresenceState} (tag, identity, place, whether the tab is visible);
 * the room of the current place with each {@link CursorState}, which on home also *watches* the rooms of every page
 * behind the cards and every quiz's thinking room read-only at about 4 Hz; and in a run the quiz's thinking room, where
 * the learner's drafts go as a {@link ThinkingState} at most twice a second. A cursor is relative (0…1) to an anchor
 * every learner at that place renders (`data-presence-anchor`: cards, the leaderboard, a task card, an item
 * `item:<id>`, a category `category:<id>`), so it survives other viewports and randomized item orders; a drag names the
 * item it carries. State frames go out at most {@link PRESENCE_FRAME_HZ} times a second, latest state wins; a lost socket
 * reconnects with jittered backoff — ever more slowly while sessions keep ending right after they began — and sends its
 * latest state and watch again. Others' cursors are decorative (`aria-hidden`); their name labels are written in the ink
 * that reads on their palette colour and step aside from the control that has keyboard focus. The roster is text for
 * everyone: the online count in the navbar, who is where on the learner card, learners in a quiz on its card and online
 * marks in the leaderboard.
 *
 * Cursors cross devices: a pointer on a desktop, a finger on a phone or a tablet are the same cursor (a touch has no hover,
 * so it stays where the finger last was), and a cursor on an anchor beyond this device's screen — a tile scrolled away, a
 * card this layout does not show — is a name pinned to the screen edge it lies beyond (`data-edge`), so no peer vanishes.
 *
 * @see ../../../../🔨️modules/👥️presence/🟦️.ts — rooms, admission checks, the roster and the thinking crowd of the core
 * @see ../../../../../🖥️server/🛣️routes-and-sockets/🟦️.ts — `presenceSocketUrl`, the `semio.presence.v1` frames including `watch`
 */

import { Suspense, cloneElement, createContext, lazy, useContext, useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type ReactElement, type ReactNode } from "react";
import { CARRIED_EVENT } from "../🤏️drag/📣️carried/🟦️.ts";
import { type Anchor, type CourseView, type Cursor, type Place, type PresenceState } from "@semio-tech/course";
import { Icon, Scrollable, SharedBorderRow, SharedBorderRowCell, presenceColor, presencePaint, sharedBorderlessBoxProps, useLevel, useMediaQuery, windowFrameChipLevel } from "@semio-tech/ui-react/chrome";
import { type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { CardIcon, cn } from "../🪟️chrome/🟦️.tsx";
import { type PresenceChannel } from "./🧭️places/🟦️.ts";
import { EMPTY_PRESENCE_VIEW, PRESENCE_ANCHORS, type PeerCursor, placeText, type PresenceView } from "./👁️view/🟦️.ts";

//#region ⚛️React
interface PresenceContextValue {
  readonly view: PresenceView;
  readonly showCursors: boolean;
  readonly setTask: (task: string | undefined) => void;
}

const PresenceContext = createContext<PresenceContextValue>({ view: EMPTY_PRESENCE_VIEW, showCursors: true, setTask: () => undefined });

/** 📺️ Makes `view` the presence every screen below shows (others' cursors only while `showCursors`), and `setTask`
 * where the run screen reports its task. */
export function PresenceProvider(props: { readonly view: PresenceView; readonly showCursors?: boolean; readonly setTask: (task: string | undefined) => void; readonly children: ReactNode }): ReactElement {
  return <PresenceContext.Provider value={{ view: props.view, showCursors: props.showCursors ?? true, setTask: props.setTask }}>{props.children}</PresenceContext.Provider>;
}

/** 👁️ The presence the screens show. */
export function usePresenceView(): PresenceView {
  return useContext(PresenceContext).view;
}

/** 📌️ Reports the task on screen for the learner's place, and none once the screen leaves. */
export function usePresenceTask(task: string | undefined): void {
  const { setTask } = useContext(PresenceContext);
  useEffect(() => {
    setTask(task);
    return () => setTask(undefined);
  }, [setTask, task]);
}

/** 👀️ Whether the page is visible (a hidden tab is away). */
export function useDocumentVisible(): boolean {
  const [visible, setVisible] = useState(() => typeof document === "undefined" || document.visibilityState !== "hidden");
  useEffect(() => {
    const change = (): void => setVisible(document.visibilityState !== "hidden");
    document.addEventListener("visibilitychange", change);
    return () => document.removeEventListener("visibilitychange", change);
  }, []);
  return visible;
}

/** 📐️ The cursor at viewport point (`x`, `y`) relative to `anchor`'s box, clamped to [0, 1] and rounded to 10⁻⁴;
 * `undefined` for an element without an anchor key or without a box. */
export function cursorAt(anchor: HTMLElement, x: number, y: number): Cursor | undefined {
  const key = anchor.dataset.presenceAnchor;
  const box = anchor.getBoundingClientRect();
  if (key === undefined || box.width <= 0 || box.height <= 0) return undefined;
  const unit = (value: number): number => Math.round(Math.min(1, Math.max(0, value)) * 10_000) / 10_000;
  return { anchor: key, x: unit((x - box.left) / box.width), y: unit((y - box.top) / box.height) };
}

/** 🌐️ The whole viewport remains an anchor between cards and outside semantic landmarks. */
export function viewportCursor(x: number, y: number): Cursor | undefined {
  if (window.innerWidth <= 0 || window.innerHeight <= 0) return undefined;
  const unit = (value: number): number => Math.round(Math.min(1, Math.max(0, value)) * 10_000) / 10_000;
  return { anchor: PRESENCE_ANCHORS.viewport, x: unit(x / window.innerWidth), y: unit(y / window.innerHeight) };
}

function anchorOf(target: EventTarget | null): HTMLElement | null {
  return target instanceof Element ? target.closest<HTMLElement>("[data-presence-anchor]") : null;
}

function draggedItem(target: EventTarget | null, held = false): string | undefined {
  if (!(target instanceof Element) || (!held && target.closest("[data-course-grip]") === null)) return undefined;
  return target.closest<HTMLElement>("[data-course-item]")?.dataset.courseItem;
}

/** 📄️ Feeds `presence` from the document: the pointer over its nearest anchor (a card, an item, a category), also while
 * pressed, the item a grip drags, or a still press has picked up, until release, nothing once the mouse leaves the page or the window loses focus, and
 * the anchor holding keyboard focus while the keyboard moves it. A touch has no hover: it is shared like a pointer while
 * the finger presses and pans (the browser cancels the pointer when a pan starts, so the touch itself carries on), and
 * its last position stays after the finger lifts or the page scrolls — only a mouse leaving, a blur or a hidden tab
 * clears it. A press takes its own target; only a pressed move looks beneath the pointer (a captured drag), because hit-testing forces a synchronous layout on the pointerdown task. */
export function usePresencePointer(presence: PresenceChannel, enabled = true): void {
  useEffect(() => {
    if (typeof document === "undefined") return;
    if (!enabled) { presence.point(undefined); presence.focusOn(undefined); presence.drag(undefined); return; }
    let keyboard = false;
    let panning = false;
    const point = (event: PointerEvent, beneath: boolean): void => {
      const target = beneath && event.buttons !== 0 && typeof document.elementFromPoint === "function" ? document.elementFromPoint(event.clientX, event.clientY) ?? event.target : event.target;
      const anchor = anchorOf(target);
      presence.point((anchor === null ? undefined : cursorAt(anchor, event.clientX, event.clientY)) ?? viewportCursor(event.clientX, event.clientY));
    };
    const move = (event: PointerEvent): void => point(event, true);
    const down = (event: PointerEvent): void => {
      keyboard = false;
      panning = false;
      presence.focusOn(undefined);
      point(event, false);
      presence.drag(draggedItem(event.target));
    };
    const carried = (event: Event): void => presence.drag(draggedItem(event.target, true));
    const up = (event?: PointerEvent): void => {
      if (event?.type === "pointercancel" && event.pointerType === "touch") panning = true;
      presence.drag(undefined);
    };
    const touch = (event: TouchEvent): void => {
      const finger = event.touches[0];
      if (!panning || finger === undefined) return;
      const anchor = anchorOf(event.target);
      presence.point((anchor === null ? undefined : cursorAt(anchor, finger.clientX, finger.clientY)) ?? viewportCursor(finger.clientX, finger.clientY));
    };
    const leave = (event?: PointerEvent): void => {
      if (event?.pointerType === "touch") return;
      presence.point(undefined);
      presence.drag(undefined);
    };
    const key = (event: KeyboardEvent): void => {
      keyboard = true;
      presence.focusOn(anchorOf(document.activeElement)?.dataset.presenceAnchor);
      if (event.key === "Escape") presence.drag(undefined);
    };
    const focusIn = (event: FocusEvent): void => presence.focusOn(keyboard ? anchorOf(event.target)?.dataset.presenceAnchor : undefined);
    const focusOut = (event: FocusEvent): void => {
      if (event.relatedTarget === null) presence.focusOn(undefined);
    };
    const root = document.documentElement;
    document.addEventListener("pointermove", move, { passive: true });
    document.addEventListener(CARRIED_EVENT, carried);
    document.addEventListener("pointerdown", down, { capture: true, passive: true });
    window.addEventListener("pointerup", up, { capture: true });
    window.addEventListener("pointercancel", up, { capture: true });
    root.addEventListener("pointerleave", leave);
    document.addEventListener("touchmove", touch, { passive: true });
    const blur = (): void => { leave(); presence.focusOn(undefined); };
    window.addEventListener("blur", blur);
    const visibility = (): void => { if (document.visibilityState === "hidden") blur(); };
    document.addEventListener("visibilitychange", visibility);
    document.addEventListener("keydown", key, { capture: true });
    document.addEventListener("focusin", focusIn);
    document.addEventListener("focusout", focusOut);
    return () => {
      document.removeEventListener("pointermove", move);
      document.removeEventListener(CARRIED_EVENT, carried);
      document.removeEventListener("pointerdown", down, { capture: true });
      window.removeEventListener("pointerup", up, { capture: true });
      window.removeEventListener("pointercancel", up, { capture: true });
      root.removeEventListener("pointerleave", leave);
      document.removeEventListener("touchmove", touch);
      window.removeEventListener("blur", blur);
      document.removeEventListener("visibilitychange", visibility);
      document.removeEventListener("keydown", key, { capture: true });
      document.removeEventListener("focusin", focusIn);
      document.removeEventListener("focusout", focusOut);
    };
  }, [presence, enabled]);
}

function appearance(): "light" | "dark" {
  return typeof document !== "undefined" && document.documentElement.classList.contains("dark") ? "dark" : "light";
}

/** 🖋️ The relative luminance above which black ink contrasts more with a colour than white ink does: where
 * `(L + 0.05) / 0.05` equals `1.05 / (L + 0.05)`. Either ink then reaches at least 4.58 : 1 on any colour. */
const INK_FLIP_LUMINANCE = Math.sqrt(1.05 * 0.05) - 0.05;

function channel(value: number): number {
  return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

/** 🖊️ The ink that reads on the palette colour of roster slot `colour` in `appearance`: black or white, whichever
 * contrasts more by the WCAG relative luminance of that colour. */
export function peerInk(colour: number, appearance: "light" | "dark"): string {
  const { h, s, l } = presenceColor(colour, appearance);
  const chroma = s * Math.min(l, 1 - l);
  const part = (offset: number): number => {
    const turn = (offset + h / 30) % 12;
    return l - chroma * Math.max(-1, Math.min(turn - 3, 9 - turn, 1));
  };
  const luminance = 0.2126 * channel(part(0)) + 0.7152 * channel(part(8)) + 0.0722 * channel(part(4));
  return luminance > INK_FLIP_LUMINANCE ? "#000000" : "#ffffff";
}

/** 🎨️ The custom properties that colour a learner of roster slot `colour`: `--course-peer` in the current appearance, and
 * the ink of its name label for either appearance (`--course-peer-ink-light`, `--course-peer-ink-dark`), of which the
 * stylesheet takes the one the document shows. */
export function paintStyle(colour: number): CSSProperties {
  return { ["--course-peer" as string]: presencePaint(colour, appearance()), ["--course-peer-ink-light" as string]: peerInk(colour, "light"), ["--course-peer-ink-dark" as string]: peerInk(colour, "dark") } as CSSProperties;
}

function anchorSelector(anchor: string): string {
  return `[data-presence-anchor="${typeof CSS !== "undefined" && typeof CSS.escape === "function" ? CSS.escape(anchor) : anchor}"]`;
}

/** 🫣️ How far (px) a name label keeps from the control that has focus (WCAG 2.2 SC 2.4.11, focus not obscured). */
export const PEER_LABEL_CLEARANCE_PX = 24;

const LABEL_OFFSET = { cursor: { left: 16, top: 24 }, focus: { left: 0, top: 0 } } as const;

/** ⌨️ The box of the control that has focus in the document, if any. */
function focusedBox(): DOMRect | undefined {
  const active = typeof document === "undefined" ? null : document.activeElement;
  if (active === null || active === document.body) return undefined;
  const box = active.getBoundingClientRect();
  return box.width > 0 && box.height > 0 ? box : undefined;
}

/** 🔖️ Whether the name label of a mark placed at (`left`, `top`) would lie over `focus` or closer to it than
 * {@link PEER_LABEL_CLEARANCE_PX}. */
function covers(mark: HTMLElement, left: number, top: number, focus: DOMRect): boolean {
  const label = mark.querySelector<HTMLElement>(".course-peer-label");
  if (label === null) return false;
  const offset = LABEL_OFFSET[mark.dataset.peer === "focus" ? "focus" : "cursor"];
  const x = left + offset.left;
  const y = top + offset.top;
  const reach = PEER_LABEL_CLEARANCE_PX;
  return x < focus.right + reach && x + label.offsetWidth > focus.left - reach && y < focus.bottom + reach && y + label.offsetHeight > focus.top - reach;
}

/** 🧷️ Resolves the visible owner or observed anchor while excluding held screens and inert page previews. */
function visibleAnchor(element: HTMLElement): boolean {
  if (element.closest("[hidden]") !== null) return false;
  if (element.closest("[inert]") === null) return true;
  return element.closest("[data-follow-screen]") !== null && element.closest<HTMLElement>("[data-course-grid]")?.hasAttribute("data-grid-active") === true && element.closest("[data-layered-pane][inert]") === null;
}

/** 🧭️ The part of the viewport a peer can be seen in: between the navbar and the footer, above the lane the pets walk in (`--course-pets-lane`), so a pinned name never covers a pet or the footer. */
function peerBounds(): { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number } {
  const bar = document.querySelector("[data-course-bar]")?.getBoundingClientRect();
  const footer = document.querySelector("[data-presence-footer]")?.getBoundingClientRect();
  const lane = document.querySelector<HTMLElement>(".course-app[data-pets-lane]");
  const reserved = lane === null ? "" : getComputedStyle(lane).getPropertyValue("--course-pets-lane").trim();
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
  const clearance = reserved.endsWith("rem") ? parseFloat(reserved) * (Number.isFinite(rem) ? rem : 16) : 0;
  return { left: 0, top: bar === undefined ? 0 : Math.max(0, bar.bottom), right: window.innerWidth, bottom: (footer === undefined || footer.top <= 0 ? window.innerHeight : footer.top) - clearance };
}

/** 📌️ Pins the cursor mark `mark` at (`left`, `top`) to the edge of `bounds` it lies beyond, its name label inside, and
 * names that edge in `data-edge` (`top`, `bottom`, `left`, `right`); a mark inside the bounds loses the attribute. The
 * peer points at an anchor this device lays out beyond the screen (a tile scrolled away on a phone, a card on another
 * page of the strip), so its name shows where to look. */
function pinToEdge(mark: HTMLElement, left: number, top: number, bounds: ReturnType<typeof peerBounds>): { readonly left: number; readonly top: number } {
  const label = mark.querySelector<HTMLElement>(".course-peer-label");
  const width = label?.offsetWidth ?? 0;
  const height = label?.offsetHeight ?? 0;
  const overflow = { top: bounds.top - top, bottom: top - bounds.bottom, left: bounds.left - left, right: left - bounds.right };
  const [edge, beyond] = (Object.entries(overflow) as [keyof typeof overflow, number][]).reduce((worst, entry) => (entry[1] > worst[1] ? entry : worst));
  if (beyond <= 0) {
    mark.removeAttribute("data-edge");
    return { left, top };
  }
  mark.dataset.edge = edge;
  return { left: Math.max(bounds.left, Math.min(left, bounds.right - width)), top: Math.max(bounds.top, Math.min(top, bounds.bottom - height)) };
}

/** 📍️ Moves every peer mark of `layer` onto its anchor's box as laid out now. A cursor whose anchor is not on screen
 * joins the away lane along the bottom edge (`data-edge="away"`); other marks whose anchor is not on screen, and all
 * of them with `within`, hide. Without `within`, anchors are looked up in the document outside inert pages and placed in viewport pixels, and a
 * mark whose name label would cover the control that has keyboard focus is marked `data-shy` (its label hides, the
 * pointer or frame stays); with `within`, inside it only and placed in its own (unscaled) pixels, so marks inside a
 * page scaled on the overview follow. */
export function placePeers(layer: HTMLElement, within?: HTMLElement): void {
  const frame = within?.getBoundingClientRect();
  const scale = within === undefined || frame === undefined || within.offsetWidth <= 0 ? 1 : frame.width / within.offsetWidth;
  const focus = within === undefined ? focusedBox() : undefined;
  const bounds = within === undefined ? peerBounds() : undefined;
  let lane = bounds?.left ?? 0;
  const away = (mark: HTMLElement): void => {
    if (bounds === undefined || mark.dataset.peer !== "cursor") { mark.hidden = true; return; }
    mark.hidden = false;
    mark.dataset.edge = "away";
    mark.removeAttribute("data-shy");
    const label = mark.querySelector<HTMLElement>(".course-peer-label");
    mark.style.transform = `translate(${lane}px, ${bounds.bottom - (label?.offsetHeight ?? 0)}px)`;
    lane += (label?.offsetWidth ?? 0) + 4;
  };
  for (const mark of layer.querySelectorAll<HTMLElement>("[data-peer]")) {
    mark.removeAttribute("data-edge");
    if (mark.dataset.anchor === PRESENCE_ANCHORS.viewport) {
      mark.hidden = within !== undefined && (within.offsetWidth <= 0 || within.offsetHeight <= 0);
      const left = Number(mark.dataset.x) * (within?.offsetWidth ?? window.innerWidth);
      const top = Number(mark.dataset.y) * (within?.offsetHeight ?? window.innerHeight);
      mark.style.transform = `translate(${left}px, ${top}px)`;
      mark.toggleAttribute("data-shy", focus !== undefined && covers(mark, left, top, focus));
      continue;
    }
    const selector = anchorSelector(mark.dataset.anchor ?? "");
    const target = within === undefined ? ([...document.querySelectorAll<HTMLElement>(selector)].find(visibleAnchor) ?? null) : within.querySelector<HTMLElement>(selector);
    if (target === null || target.closest("[hidden]") !== null) { away(mark); continue; }
    const seen = target.getBoundingClientRect();
    if (seen.width <= 0 || seen.height <= 0) { away(mark); continue; }
    const box = frame === undefined ? seen : { left: (seen.left - frame.left) / scale, top: (seen.top - frame.top) / scale, width: seen.width / scale, height: seen.height / scale };
    mark.hidden = false;
    const aimed = { left: mark.dataset.peer === "focus" ? box.left : box.left + Number(mark.dataset.x) * box.width, top: mark.dataset.peer === "focus" ? box.top : box.top + Number(mark.dataset.y) * box.height };
    const { left, top } = bounds !== undefined && mark.dataset.peer === "cursor" ? pinToEdge(mark, aimed.left, aimed.top, bounds) : aimed;
    mark.style.transform = `translate(${left}px, ${top}px)`;
    if (mark.dataset.peer === "focus") {
      mark.style.width = `${box.width}px`;
      mark.style.height = `${box.height}px`;
    }
    mark.toggleAttribute("data-shy", focus !== undefined && covers(mark, left, top, focus));
  }
}

function PeerMarks(props: { readonly peers: readonly PeerCursor[]; readonly itemLabel?: (item: string) => string | undefined }): ReactElement {
  const { itemLabel } = props;
  return (
    <>
      {props.peers.map((peer) => {
        const label = peer.drag === undefined ? peer.label : `${peer.label} ▸ ${itemLabel?.(peer.drag) ?? peer.drag}`;
        return (
          <div key={peer.session} style={paintStyle(peer.colour)}>
            {peer.focus === undefined ? null : (
              <div data-peer="focus" data-anchor={peer.focus} data-tag={peer.tag} hidden className="course-peer-focus">
                <span className="course-peer-label">{peer.label}</span>
              </div>
            )}
            {peer.cursor === undefined ? null : (
              <div data-peer="cursor" data-anchor={peer.cursor.anchor} data-x={peer.cursor.x} data-y={peer.cursor.y} data-tag={peer.tag} data-drag={peer.drag} hidden className="course-peer">
                <svg viewBox="0 0 14.666391 23.899563" width="14.666391" height="23.899563" className="course-peer-arrow">
                  <g transform="translate(-219.91582,-287.95767)">
                    <path d="m 220.04082,288.26777 v 23.46446 h 5.64666 v -17.59835 z" />
                    <path d="m 226.42314,294.89902 7.98557,8.29594 -3.99279,4.14797 -3.99278,-4.14797 z" />
                  </g>
                </svg>
                <span className="course-peer-label">{label}</span>
              </div>
            )}
          </div>
        );
      })}
    </>
  );
}

function usePlacing(layer: { readonly current: HTMLDivElement | null }, active: boolean, within?: () => HTMLElement | null, everyMs = 500): void {
  useLayoutEffect(() => {
    if (layer.current !== null) placePeers(layer.current, within?.() ?? undefined);
  });
  useEffect(() => {
    if (!active) return;
    let frame = 0;
    const place = (): void => {
      if (layer.current !== null) placePeers(layer.current, within?.() ?? undefined);
    };
    const schedule = (): void => {
      if (typeof requestAnimationFrame !== "function") return place();
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(place);
    };
    window.addEventListener("resize", schedule);
    document.addEventListener("scroll", schedule, { capture: true, passive: true });
    document.addEventListener("focusin", schedule);
    const timer = setInterval(schedule, everyMs);
    return () => {
      window.removeEventListener("resize", schedule);
      document.removeEventListener("scroll", schedule, { capture: true });
      document.removeEventListener("focusin", schedule);
      clearInterval(timer);
      if (typeof cancelAnimationFrame === "function") cancelAnimationFrame(frame);
    };
  }, [active]);
}

/** 🖱️ Other learners' pointers, keyboard focus and drags over the page in their palette colours, labelled with their
 * names ("Anna ▸ Tea light" while dragging) — decorative (`aria-hidden`, never hit by the pointer); positions follow
 * layout on every render, scroll and resize, and glide between frames unless the learner prefers reduced motion. */
export function PresenceOverlay(props: { readonly view: PresenceView; readonly show: boolean; readonly itemLabel?: (item: string) => string | undefined }): ReactElement | null {
  const { view, show } = props;
  const layer = useRef<HTMLDivElement>(null);
  const active = show && view.peers.length > 0;
  usePlacing(layer, active);
  if (!active) return null;
  return (
    <div ref={layer} aria-hidden="true" data-presence-layer="" className="pointer-events-none fixed inset-0 z-50 overflow-hidden">
      <PeerMarks peers={view.peers} itemLabel={props.itemLabel} />
    </div>
  );
}

/** 🟢️ A learner's online mark in its palette colour, named for assistive technology. */
export function OnlineMark(props: { readonly colour: number; readonly text: CourseText }): ReactElement {
  return (
    <>
      <span aria-hidden="true" className="course-online" style={paintStyle(props.colour)} />
      <span className="sr-only">{props.text("course.presence.onlineMark")}</span>
    </>
  );
}


/** 🃏️ Named colour badges show occupants of a card's pages and home learners pointing or focusing at that card. */
export function CardPresence(props: { readonly anchor: Anchor; readonly accepts: (place: Place, view?: PresenceState["view"]) => boolean; readonly text: CourseText }): ReactElement | null {
  const { roster, peers, colours, me } = usePresenceView();
  const level = windowFrameChipLevel(useLevel());
  const pointing = new Set(peers.filter((peer) => peer.cursor?.anchor === props.anchor || peer.focus === props.anchor).map((peer) => peer.tag));
  const learners = roster?.learners.filter((learner) => learner.active && (props.accepts(learner.place, learner.view) || pointing.has(learner.tag))) ?? [];
  if (learners.length === 0) return null;
  return (
    <ul role="list" data-card-presence={props.anchor} aria-label={props.text("course.presence.online", { count: learners.length })} className="course-card-presence">
      {learners.map((learner) => (
        <li key={learner.tag} data-tag={learner.tag} style={paintStyle(colours.get(learner.tag) ?? 0)} data-level={level} data-glass-chip="" className="course-card-peer ui-glass">
          <span aria-hidden="true" className="course-online" />
          <span className="course-name">{learner.display}{learner.tag === me ? ` (${props.text("course.presence.you")})` : ""}</span>
        </li>
      ))}
    </ul>
  );
}
/** 🚥️ The online count for the navbar: a people icon and the number, the words for assistive technology and wide
 * screens. Nothing until the roster room is joined. */
export function PresenceStatus(props: { readonly text: CourseText; readonly cell?: boolean }): ReactElement | null {
  const { roster } = usePresenceView();
  if (roster === undefined) return null;
  return (
    <p data-presence-status="" {...(props.cell ? { "data-shared-border-cell": "" } : undefined)} className={cn("m-0 flex min-w-0 items-center gap-single text-xs text-muted-foreground md:px-single", props.cell && "px-single py-1")}>
      <Icon icon="users" size="small" className="shrink-0" />
      <span aria-hidden="true" className="tabular-nums md:hidden">
        {roster.online}
      </span>
      <span className="max-md:sr-only">{props.text("course.presence.online", { count: roster.online })}</span>
    </p>
  );
}

/** 📱️ The widths below which the footer roster is one cell and a popover (a tablet from 768 px keeps the inline roster). */
const LazyRosterPopover = lazy(() => import("./📱️roster/🟦️.tsx").then(({ RosterPopover }) => ({ default: RosterPopover })));

const PHONE_QUERY = "(max-width: 767px)";

/** 📱️ The roster of a phone: one cell of the people icon, the online count and the coloured marks of those online — the only part that is eager — opening a popover that spans the screen from the footer's top hairline (no inset, no side or bottom border of its own) of full-width touch cells, one per learner, that scrolls within the visible height. Following closes it; Escape closes it and returns focus to the cell. The popover is a chunk of its own, `../📱️roster`, which the cell stands in for until it has arrived.
 *
 * @see ./📱️roster/🟦️.tsx */
function PhoneRoster(props: { readonly course?: CourseView; readonly text: CourseText; readonly locale: CourseLocale; readonly following?: string; readonly onFollow: (tag: string) => void; readonly onStop: () => void }): ReactElement | null {
  const { text } = props;
  const { roster, colours } = usePresenceView();
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const [rise, setRise] = useState(0);
  useLayoutEffect(() => {
    if (!open) return;
    const measure = (): void => setRise(window.innerHeight - (trigger.current?.getBoundingClientRect().top ?? window.innerHeight));
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, [open]);
  const change = (next: boolean): void => {
    setOpen(next);
    if (!next) setTimeout(() => trigger.current?.focus(), 0);
  };
  if (roster === undefined) return null;
  const cell = (
    <button ref={trigger} type="button" data-shared-border-cell="" data-presence-status="" data-presence-roster-trigger="" aria-label={`${text("course.presence.online", { count: roster.online })} · ${text("course.presence.whoIsWhere")}`} className="course-cell min-w-0 shrink">
      <Icon icon="users" size="small" className="shrink-0" />
      <span aria-hidden="true" className="tabular-nums">{roster.online}</span>
      <span aria-hidden="true" className="flex min-w-0 items-center gap-single overflow-hidden">{roster.learners.slice(0, 8).map((learner) => <span key={learner.tag} className="course-online" style={paintStyle(colours.get(learner.tag) ?? 0)} />)}</span>
    </button>
  );
  return (
    <Suspense fallback={cloneElement(cell, { onClick: () => change(true) })}>
      <LazyRosterPopover trigger={cell} open={open} onOpenChange={change} rise={rise} course={props.course} text={text} locale={props.locale} following={props.following} onFollow={props.onFollow} onStop={props.onStop} />
    </Suspense>
  );
}

/** 🫂️ The always available footer roster, on a phone as on a desktop (a horizontal scroll holds more learners than fit); each public peer view is a keyboard and touch reachable follow button. */
export function PresenceFooter(props: { readonly course?: CourseView; readonly text: CourseText; readonly locale: CourseLocale; readonly following?: string; readonly followingName?: string; readonly waiting?: boolean; readonly onFollow: (tag: string) => void; readonly onStop: () => void }): ReactElement | null {
  const { roster, me, colours } = usePresenceView();
  const phone = useMediaQuery(PHONE_QUERY);
  if (roster === undefined && props.following === undefined) return null;
  const { text, locale, course } = props;
  return (
    <SharedBorderRow as="section" framed={false} data-presence-footer="" data-following={props.following} aria-label={text("course.presence.whoIsWhere")} className="min-w-0 text-xs">
      {phone ? null : <PresenceStatus text={text} cell />}
      {props.waiting ? <SharedBorderRowCell role="status">{text("course.presence.followWaiting", { name: props.followingName ?? props.following ?? "" })}</SharedBorderRowCell> : null}
      {phone ? <PhoneRoster course={course} text={text} locale={locale} following={props.following} onFollow={props.onFollow} onStop={props.onStop} /> : <>
      <SharedBorderRowCell className="min-w-0 p-0"><Scrollable orientation="horizontal"><SharedBorderRow as="ul" framed={false} role="list" className="relative m-0 list-none p-0">
        {(roster?.learners ?? []).map((learner) => {
          const own = learner.tag === me;
          const label = `${learner.display}${own ? ` (${text("course.presence.you")})` : ""}`;
          const where = `${placeText(learner.place, course, text, locale)}${learner.active ? "" : ` (${text("course.presence.away")})`}`;
          return own ? (
            <SharedBorderRowCell as="li" key={learner.tag} className="shrink-0 gap-single whitespace-nowrap"><OnlineMark colour={colours.get(learner.tag) ?? 0} text={text} /><span>{label}</span><span className="sr-only"> · {where}</span></SharedBorderRowCell>
          ) : (
            <SharedBorderRowCell as="li" key={learner.tag} className="shrink-0 p-0">
              <button type="button" data-follow-user={learner.tag} aria-label={text("course.presence.follow", { name: learner.display })} aria-pressed={props.following === learner.tag} disabled={learner.view === undefined} title={where} onClick={() => props.onFollow(learner.tag)} className="course-target inline-flex h-full w-full cursor-pointer items-center gap-single whitespace-nowrap border-0 px-single py-1 text-foreground hover:bg-hover-interactive-fill disabled:cursor-default disabled:text-muted-foreground">
                <OnlineMark colour={colours.get(learner.tag) ?? 0} text={text} /><span>{label}</span>
              </button>
            </SharedBorderRowCell>
          );
        })}
      </SharedBorderRow></Scrollable></SharedBorderRowCell>
      </>}
      {props.following === undefined || phone ? null : <SharedBorderRowCell className="p-0"><button type="button" data-follow-stop="" onClick={props.onStop} className="course-target h-full w-full cursor-pointer border-0 px-single py-1 text-foreground hover:bg-hover-interactive-fill"><span className="inline-flex items-center gap-single"><CardIcon icon="x" />{text("course.presence.stopFollowing")}</span></button></SharedBorderRowCell>}
      <span role="status" className="sr-only">{props.following === undefined ? "" : text("course.presence.following", { name: roster?.learners.find((learner) => learner.tag === props.following)?.display ?? props.followingName ?? props.following })}</span>
    </SharedBorderRow>
  );
}

/** 🗒️ Who is where, as text: the online count and a disclosure listing every learner online with the place, the own
 * entry marked and learners whose tab is hidden marked away. */
export function PresenceList(props: { readonly course: CourseView; readonly text: CourseText; readonly locale: CourseLocale; readonly className?: string }): ReactElement | null {
  const { course, text, locale } = props;
  const { roster, me, colours } = usePresenceView();
  if (roster === undefined) return null;
  return (
    <details data-presence-list="" className={cn("relative min-h-0 text-xs", props.className)}>
      <summary {...sharedBorderlessBoxProps} className="course-target cursor-pointer text-foreground">
        {text("course.presence.online", { count: roster.online })} · {text("course.presence.whoIsWhere")}
      </summary>
      <Scrollable className="max-h-[40vh]">
        <SharedBorderRow as="ul" role="list" orientation="vertical" className="m-0 list-none p-0 text-muted-foreground">
          {roster.learners.map((learner) => (
            <SharedBorderRowCell as="li" key={learner.tag} className="flex-wrap gap-x-single">
              <OnlineMark colour={colours.get(learner.tag) ?? 0} text={text} />
              <span className="course-name text-foreground">
                {learner.display}
                {learner.tag === me ? ` (${text("course.presence.you")})` : ""}
              </span>
              <span>
                – {placeText(learner.place, course, text, locale)}
                {learner.active ? "" : ` (${text("course.presence.away")})`}
              </span>
            </SharedBorderRowCell>
          ))}
        </SharedBorderRow>
      </Scrollable>
    </details>
  );
}
//#endregion ⚛️React
