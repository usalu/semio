/** 🧩️ What every task interaction shares: its props, polite announcements of moves for screen readers, focus that
 * follows an item after it moved, the two pointer ways of moving an item (drag it, or tap it and then its place) with
 * the grip that starts a drag at once, the field a numeric guess is typed into and the
 * hints of an easy run — each a question about two concrete items beside what it is about, with a question mark in a
 * circle, and spoken once when it appears.
 *
 * @see https://www.w3.org/WAI/WCAG22/Techniques/aria/ARIA22 — status messages through `role="status"`
 */

import { useCallback, useEffect, useLayoutEffect, useRef, useState, type FocusEvent, type HTMLAttributes, type KeyboardEvent, type MouseEvent, type PointerEvent, type ReactElement } from "react";
import type { Answer, CompareHint, Hint, Quantity, SheetTask, Slug, Text } from "@semio-tech/course";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { startPointerDrag } from "../🤏️drag/🟦️.ts";
import { needsReveal } from "./🧮️reveal/🟦️.ts";
import type { CourseLabelKey } from "../🌐️i18n/🟦️.ts";
import { SharedBorderRow } from "@semio-tech/ui-react/chrome";
import { CELL, GROUP, cn, useAnnouncement, type Announcement } from "../🪟️chrome/🟦️.tsx";
import { formatCount, formatQuantity, formatTimes, parseQuantity, quantityReading, quantitySymbol, quantityUnits, splitGuess, withUnit } from "../📏️quantity/🟦️.ts";

/** 🧾️ The props of one task interaction: the presented task, the learner's current answer and where changes go; the
 * `hints` the run gives on the recorded answer (none unless the challenge hints) and whether the task is `locked`
 * because its time is up — then it shows the answer but takes no change, its controls say why, and an entry typed but
 * not committed when the lock came is handed on as a last answer when it reads as one, else lost through `onDropped`. */
export interface TaskViewProps<T extends SheetTask, A extends Answer> {
  readonly task: T;
  readonly answer: A | undefined;
  readonly onAnswer: (answer: A) => void;
  readonly text: CourseText;
  readonly locale: CourseLocale;
  readonly hints?: readonly Hint[];
  readonly locked?: boolean;
  readonly onDropped?: () => void;
}

/** 🔒️ What describes every control of a locked task, `id` for their `aria-describedby`: hidden itself, since the clock
 * shows it, but read with each control. */
export function LockedNote(props: { readonly id: string; readonly text: CourseText }): ReactElement {
  return (
    <span id={props.id} hidden>
      {props.text("course.task.locked")}
    </span>
  );
}

/** 🧷️ The ids that describe a control, joined, or `undefined` when none does. */
export function describedBy(...ids: readonly (string | undefined)[]): string | undefined {
  const joined = ids.filter((id) => id !== undefined).join(" ");
  return joined === "" ? undefined : joined;
}

/** 🧱️ The class of a drop zone (the pool, a category bin): a frame whose outline the drag highlight fills; its parts are
 * a heading, notes and a list of rows, all cells of the frame, so the zone has no inset box of its own. */
export const DROP_ZONE_CLASS = "course-block course-bin";

/** 🧱️ A drop zone (the pool, a category bin, a list of items): one frame of the compositor, its parts cells divided by one hairline. */
export function Zone(props: HTMLAttributes<HTMLElement> & { readonly "data-course-drop"?: string; readonly "data-presence-anchor"?: string; readonly "data-flush"?: string }): ReactElement {
  const { className, ...rest } = props;
  return <SharedBorderRow {...rest} as="section" orientation="vertical" className={cn(DROP_ZONE_CLASS, className)} />;
}

/** 🔽️ A select of a task: the control height, the course's select skin. */
export const SELECT_CLASS = "course-select";

/** 🔘️ A small square action of a task row (move, unassign): the control height on both sides. */
export const ICON_BUTTON_CLASS = "course-icon-button";

/** ⏱️ How long a select-driven task waits before it announces a change: a closed select commits every option the arrow
 * keys pass, so only where the item ends up is spoken. */
export const SELECT_ANNOUNCEMENT_DELAY_MS = 400;

/** 🎯️ Asks to focus the element with a DOM id after the next render — for controls that moved or were re-created. */
export function useFocusAfterRender(): (id: string) => void {
  const pending = useRef<string | undefined>(undefined);
  useLayoutEffect(() => {
    const id = pending.current;
    if (id === undefined) return;
    pending.current = undefined;
    document.getElementById(id)?.focus();
  });
  return useCallback((id: string) => {
    pending.current = id;
  }, []);
}

/** 🔖️ A DOM id for one element of one task instance; slugs never contain the separator. */
export function elementId(scope: string, ...parts: readonly string[]): string {
  return [scope, ...parts].join("--");
}

/** 🤏️ The grip of a draggable item, where a drag starts at once; hidden from assistive technology, which uses the
 * keyboard path. A `locked` grip starts none. */
export function DragGrip(props: { readonly title: string; readonly locked?: boolean }): ReactElement {
  const { title, locked = false } = props;
  return (
    <span {...CELL} data-course-grip="" data-locked={locked ? "" : undefined} aria-hidden="true" title={title}>
      ⠿
    </span>
  );
}

/** 👇️ What lies under the point of a press. A browser hands a fingertip near a control to that control, even where the finger is on the text beside it, so the target of the event is not where the finger is.
 * @see https://w3c.github.io/pointerevents/#dfn-hit-test */
export function pressedElement(event: { readonly target: EventTarget | null; readonly currentTarget: Element; readonly clientX: number; readonly clientY: number }): Element {
  const under = typeof document.elementFromPoint === "function" ? document.elementFromPoint(event.clientX, event.clientY) : null;
  return under !== null && event.currentTarget.contains(under) ? under : (event.target as Element);
}

/** 🖲️ What a press on an item leaves to the control, or the pannable mockup, it is on. */
const OWN_GESTURE = "button, a, input, select, textarea, summary, label, [contenteditable], .course-mockup-scroll";

/** 🫱️ Whether the browser handed a press on an item's text to a control beside it, which then must not answer it. */
export function handedOn(under: Element, target: Element): boolean {
  return under !== target && under.closest(OWN_GESTURE) === null && under.closest("[data-course-carry]") !== null && target.closest(OWN_GESTURE) !== null;
}

/** 📦️ How the items of one task are carried by a pointer: `accepts` says where an item may go, `place` puts it there,
 * `name` is what an announcement calls it. Locked, nothing is carried. */
export interface CarryOptions {
  readonly locked: boolean;
  readonly accepts: (item: string, zone: string) => boolean;
  readonly place: (item: string, zone: string) => void;
  readonly name: (item: string) => string;
  readonly announce: (message: string) => void;
  readonly text: CourseText;
}

/** 🎒️ The two pointer ways of moving an item, beside its keyboard path: drag it — at once by its grip and under a mouse,
 * under a finger after a short still press anywhere else — or tap it and then tap its place. `item` goes on the element
 * that is carried, `surface` on the element around the items and their places (`[data-course-drop]`); `picked` is the
 * tapped item waiting for its place. Escape, a second tap on it and a tap on nothing put it down. A drag under way is
 * abandoned when the task locks or leaves the page, or when the carried element leaves it. */
export function useCarry(options: CarryOptions) {
  const [picked, setPicked] = useState<string | undefined>(undefined);
  const [dragged, setDragged] = useState<string | undefined>(undefined);
  const latest = useRef(options);
  latest.current = options;
  const carried = useRef<{ readonly element: Element; readonly abandon: () => void } | undefined>(undefined);
  const { locked } = options;
  const say = useCallback((key: CourseLabelKey, item: string): void => latest.current.announce(latest.current.text(key, { item: latest.current.name(item) })), []);
  useEffect(() => {
    if (!locked) return;
    carried.current?.abandon();
    setPicked(undefined);
  }, [locked]);
  useEffect(() => {
    if (carried.current !== undefined && !carried.current.element.isConnected) carried.current.abandon();
  });
  useEffect(() => {
    const unblocked = (): void => undefined;
    window.addEventListener("touchmove", unblocked, { passive: false });
    return () => {
      window.removeEventListener("touchmove", unblocked);
      carried.current?.abandon();
    };
  }, []);
  useEffect(() => {
    if (picked === undefined) return;
    const escape = (key: globalThis.KeyboardEvent): void => {
      if (key.key !== "Escape") return;
      setPicked(undefined);
      say("course.task.unpicked", picked);
    };
    window.addEventListener("keydown", escape);
    return () => window.removeEventListener("keydown", escape);
  }, [picked, say]);

  const pressed = useRef<Element | null>(null);
  const press = (item: string) => (event: PointerEvent<HTMLElement>): void => {
    if (latest.current.locked || event.isPrimary === false || event.button !== 0) return;
    const on = pressedElement(event);
    const grip = on.closest("[data-course-grip]") !== null;
    if (!grip && on.closest(OWN_GESTURE) !== null) return;
    carried.current?.abandon();
    const abandon = startPointerDrag(event, (zone) => latest.current.place(item, zone), {
      hold: !grip && (event.pointerType === "touch" || event.pointerType === "pen"),
      accepts: (zone) => latest.current.accepts(item, zone),
      onLift: () => setDragged(item),
      onMove: () => setPicked(undefined),
      onEnd: () => setDragged(undefined),
    });
    carried.current = { element: event.currentTarget, abandon };
  };

  const point = (event: PointerEvent<HTMLElement>): void => {
    pressed.current = pressedElement(event);
  };
  const meant = (event: MouseEvent<HTMLElement>): Element => {
    const under = event.detail === 0 ? null : pressed.current;
    return under !== null && event.currentTarget.contains(under) ? under : (event.target as Element);
  };
  const unhand = (event: MouseEvent<HTMLElement>): void => {
    if (!latest.current.locked && handedOn(meant(event), event.target as Element)) event.preventDefault();
  };

  const tap = (event: MouseEvent<HTMLElement>): void => {
    const on = meant(event);
    unhand(event);
    if (latest.current.locked || on.closest(OWN_GESTURE) !== null) return;
    const item = on.closest<HTMLElement>("[data-course-carry]")?.dataset.courseCarry;
    const zone = on.closest<HTMLElement>("[data-course-drop]")?.dataset.courseDrop;
    if (picked !== undefined && item !== picked && zone !== undefined && latest.current.accepts(picked, zone)) {
      const from = [...event.currentTarget.querySelectorAll<HTMLElement>("[data-course-carry]")].find((element) => element.dataset.courseCarry === picked)?.closest<HTMLElement>("[data-course-drop]")?.dataset.courseDrop;
      if (zone !== from) {
        setPicked(undefined);
        return latest.current.place(picked, zone);
      }
    }
    const next = item === picked ? undefined : item;
    setPicked(next);
    if (next !== undefined) say("course.task.picked", next);
    else if (picked !== undefined) say("course.task.unpicked", picked);
  };

  return {
    picked,
    carrying: dragged ?? picked,
    put: (item: string, zone: string): void => {
      setPicked(undefined);
      latest.current.place(item, zone);
    },
    item: (item: string) => ({
      "data-course-drag": "",
      "data-course-carry": item,
      "data-course-picked": item === picked ? "" : undefined,
      onPointerDown: press(item),
    }),
    surface: (offers: boolean = picked !== undefined) => ({ "data-course-picking": offers ? "" : undefined, onPointerDownCapture: point, onMouseDown: unhand, onClick: tap }),
  };
}

/** 🛬️ The places of a task as one dock at the foot of the visible page, shown on a narrow screen while `item` is
 * carried: every target is in reach together, however far apart the places stand in the task. A pointer's duplicate of
 * those places, hidden from assistive technology, which uses the keyboard path. */
export function CarryDock(props: { readonly title: string; readonly places: readonly { readonly zone: string; readonly label: string }[]; readonly onPlace: (zone: string) => void }): ReactElement {
  return (
    <div {...CELL} className="course-tray" aria-hidden="true" onClick={(event) => event.stopPropagation()}>
      <p className="course-tray-title">{props.title}</p>
      <div className="course-tray-places">
        {props.places.map((place) => (
          <div
            key={place.zone}
            className="course-tray-place"
            data-course-tray={place.zone}
            onClick={(event) => {
              event.stopPropagation();
              props.onPlace(place.zone);
            }}
          >
            {place.label}
          </div>
        ))}
      </div>
    </div>
  );
}

/** 👆️ The line of a task that says how a finger moves its items; shown where the pointer is coarse. */
export function TouchHint(props: { readonly text: CourseText }): ReactElement {
  return <p className="course-notice-line course-touch-only">{props.text("course.task.touchHint")}</p>;
}

/** 🧪️ An example guess in the unit of `quantity`, such as `2 kW`. */
export function exampleGuess(quantity: Pick<Quantity, "unit" | "prefixed">): string {
  return withUnit("2", quantity.prefixed ? `k${quantity.unit}` : quantity.unit);
}

/** 🔢️ The field a numeric guess of one item is typed into, named `name`: a number, and a dropdown of the quantity's
 * units. Typing a unit accepts it in any spelling the quantity reads (`MW` and `mw` are megawatts, `gw` is gigawatts)
 * and selects that unit. What a text reads as shows beside it. It commits on Enter, on choosing a unit, and on leaving
 * the field (with the id of the element focus went to); Escape restores what was committed; an unreadable text stays,
 * flagged, until it is fixed or emptied, and an empty one removes the guess. A text left as shown never overwrites an
 * exact guess with its rounded display. A `readOnly` field keeps its guess and takes no other; when it turns read-only
 * over a text not yet committed, that text is committed once more if it reads as a guess (whoever takes it decides
 * whether it came in time), and is lost through `onDropped` if it does not. `describedBy` names what else describes it,
 * such as why it is read-only. */
export function GuessField(props: {
  readonly id: string;
  readonly name: string;
  readonly quantity: Quantity;
  readonly value: number | undefined;
  readonly onCommit: (value: number | undefined, focus: string | undefined) => void;
  readonly onDropped?: () => void;
  readonly readOnly?: boolean;
  readonly describedBy?: string;
  readonly text: CourseText;
  readonly locale: CourseLocale;
}): ReactElement {
  const { id, name, quantity, value, onCommit, readOnly = false, text, locale } = props;
  const [draft, setDraft] = useState<string | undefined>(undefined);
  const [chosen, setChosen] = useState<number | undefined>(undefined);
  const [rejected, setRejected] = useState(false);
  const units = quantityUnits(quantity);
  const reading = value === undefined ? undefined : quantityReading(value, quantity, locale);
  const shownNumber = reading?.number ?? "";
  const shownExponent = reading?.exponent ?? 0;
  const split = draft === undefined ? undefined : splitGuess(draft, quantity);
  const exponent = split?.exponent ?? chosen ?? shownExponent;
  const typed = readOnly ? shownNumber : (draft ?? shownNumber);
  const symbol = quantitySymbol(quantity, exponent);
  const guessText = draft === undefined || draft.trim() === "" ? undefined : split?.exponent !== undefined ? draft : symbol === "" ? (split?.number ?? draft) : `${split?.number ?? draft} ${symbol}`;
  const parsed = readOnly || guessText === undefined ? undefined : parseQuantity(guessText, quantity, locale);
  const example = exampleGuess(quantity);
  const errorId = `${id}--error`;
  const previewId = `${id}--preview`;
  const unitId = `${id}--unit`;
  const described = describedBy(rejected ? errorId : parsed === undefined ? undefined : previewId, props.describedBy);
  const entry = useRef<HTMLDivElement>(null);
  const reveal = useRef<(() => void) | undefined>(undefined);
  useEffect(() => () => reveal.current?.(), []);
  const watchKeyboard = (field: HTMLElement): void => {
    const view = window.visualViewport;
    if (view === null || view === undefined) return;
    reveal.current?.();
    const show = (): void => {
      const box = field.getBoundingClientRect();
      if (needsReveal(box.top, box.bottom, view.offsetTop, view.height)) field.scrollIntoView({ block: "center", behavior: "instant" });
    };
    view.addEventListener("resize", show);
    reveal.current = () => view.removeEventListener("resize", show);
  };
  const seen = useRef(value);
  const pending = useRef({ draft, shownNumber, shownExponent, chosen, value, onCommit, onDropped: props.onDropped, quantity, locale });
  pending.current = { draft, shownNumber, shownExponent, chosen, value, onCommit, onDropped: props.onDropped, quantity, locale };

  const stop = (): void => {
    setDraft(undefined);
    setChosen(undefined);
    setRejected(false);
  };

  useEffect(() => {
    if (Object.is(seen.current, value)) return;
    seen.current = value;
    setDraft(undefined);
    setChosen(undefined);
    setRejected(false);
  }, [value]);

  useEffect(() => {
    const left = pending.current;
    if (!readOnly || left.draft === undefined) return;
    setDraft(undefined);
    setChosen(undefined);
    setRejected(false);
    const current = splitGuess(left.draft, left.quantity);
    if (current.exponent === undefined && left.draft.trim() === left.shownNumber && (left.chosen === undefined || left.chosen === left.shownExponent)) return;
    if (left.draft.trim() === "" || (current.number.trim() === "" && current.exponent === undefined)) return;
    const unit = quantitySymbol(left.quantity, current.exponent ?? left.chosen ?? left.shownExponent);
    const source = current.exponent !== undefined ? left.draft : unit === "" ? current.number : `${current.number} ${unit}`;
    const settled = parseQuantity(source, left.quantity, left.locale);
    if (settled === undefined) left.onDropped?.();
    else if (settled !== left.value) left.onCommit(settled, undefined);
  }, [readOnly]);

  const commit = (focus: string | undefined): void => {
    if (readOnly || draft === undefined) return;
    const current = split ?? splitGuess(draft, quantity);
    if (current.exponent === undefined && draft.trim() === shownNumber && (chosen === undefined || chosen === shownExponent)) return stop();
    if (draft.trim() === "" || (current.number.trim() === "" && current.exponent === undefined)) {
      stop();
      return onCommit(undefined, focus);
    }
    if (parsed === undefined) return setRejected(true);
    stop();
    if (parsed !== value) onCommit(parsed, focus);
  };

  const leave = (event: FocusEvent<HTMLInputElement | HTMLSelectElement>): void => {
    const next = event.relatedTarget;
    if (next instanceof Node && entry.current?.contains(next)) return;
    commit(next instanceof HTMLElement && next.id !== "" ? next.id : undefined);
  };

  const press = (event: KeyboardEvent<HTMLInputElement>): void => {
    if (event.key === "Enter") {
      event.preventDefault();
      commit(id);
    } else if (event.key === "Escape" && draft !== undefined) {
      event.preventDefault();
      stop();
    }
  };

  const pick = (next: number): void => {
    if (readOnly) return;
    const number = draft === undefined ? shownNumber : splitGuess(draft, quantity).number;
    setChosen(next);
    setDraft(number === shownNumber ? undefined : number);
    setRejected(false);
    if (number.trim() === "") return;
    const unit = quantitySymbol(quantity, next);
    const settled = parseQuantity(unit === "" ? number : `${number} ${unit}`, quantity, locale);
    if (settled === undefined) return setRejected(true);
    if (settled !== value) onCommit(settled, unitId);
  };

  return (
    <div {...CELL} {...GROUP} data-orientation="vertical" className="course-guess">
      <div ref={entry} {...GROUP} data-orientation="horizontal" className="course-guess-entry">
        <input
          id={id}
          type="text"
          inputMode="text"
          enterKeyHint="done"
          value={typed}
          readOnly={readOnly}
          autoComplete="off"
          spellCheck={false}
          placeholder={text("course.task.guessPlaceholder", { example })}
          aria-label={name}
          aria-invalid={rejected}
          aria-describedby={described}
          {...CELL}
          className="course-input tabular-nums"
          onChange={(event) => {
            if (readOnly) return;
            const next = event.target.value;
            setDraft(next);
            setRejected(false);
            const found = splitGuess(next, quantity).exponent;
            if (found !== undefined) setChosen(found);
          }}
          onFocus={(event) => watchKeyboard(event.currentTarget)}
          onBlur={(event) => {
            reveal.current?.();
            leave(event);
          }}
          onKeyDown={press}
        />
        {units.length === 0 ? null : (
          <select id={unitId} {...CELL} className="course-select course-guess-unit tabular-nums" aria-label={text("course.task.unitFor", { name })} value={String(exponent)} disabled={readOnly} onChange={(event) => pick(Number(event.target.value))} onBlur={leave}>
            {units.map((unit) => (
              <option key={unit.symbol} value={String(unit.exponent)}>
                {unit.symbol}
              </option>
            ))}
          </select>
        )}
      </div>
      {parsed === undefined || rejected ? null : (
        <span id={previewId} {...CELL} className="tabular-nums">
          {text("course.task.guessPreview", { value: formatQuantity(parsed, quantity, locale) })}
        </span>
      )}
      {rejected ? (
        <p id={errorId} {...CELL} role="alert" className="course-guess-error">
          {text(quantity.scale === "logarithmic" ? "course.task.guessInvalidPositive" : "course.task.guessInvalid", { example })}
        </p>
      ) : null}
    </div>
  );
}

/** ❔️ The symbol of every hint, drawn in a circle: a hint asks, it never points the way. */
export const HINT_SYMBOL = "?";

/** 🏷️ How a hint names a labelled thing (an item, a category, an axis, a quantity) in `locale`: by its short form where
 * it has one, else by its label. */
export function hintName(named: { readonly label: Text; readonly short?: Text }, locale: CourseLocale): string {
  return localized(named.short ?? named.label, locale);
}

/** 🔡️ How a sentence of `locale` writes a quantity's or an axis's name inside it: English lower-cases a name's first
 * letter when its second is a lower-case letter ("Heating demand" → "heating demand"; "U-value", "CO₂", "PV yield"
 * stay), German keeps its capitalised nouns. */
const MID_SENTENCE: { readonly [L in CourseLocale]: (name: string) => string } = {
  en: (name) => {
    const [first = "", second = ""] = [...name];
    return /^\p{Ll}$/u.test(second) ? `${first.toLocaleLowerCase("en")}${name.slice(first.length)}` : name;
  },
  de: (name) => name,
};

/** 📛️ How a hint names a quantity or an axis in the middle of its question in `locale`: by its {@link hintName}, written
 * as the language writes such a name mid-sentence. */
export function hintTerm(named: { readonly label: Text; readonly short?: Text }, locale: CourseLocale): string {
  return MID_SENTENCE[locale](hintName(named, locale));
}

/** ⚖️ The question of a compare hint: the relation the learner's keys claim between `hint.item` and `hint.other`, named
 * by `label`, with the one the keys make higher first — below a factor of 1 or a difference of 0 the items swap roles
 * and the factor inverts — and always in the quantity it is about ({@link hintTerm}), so "higher" never reads as a
 * physical size. A `reversed` claim is asked about by its order alone, without a number; otherwise the factor shows in
 * words ({@link formatCount}) cut toward the claim's own side (down where it understates, up where it overstates) so
 * the question never tips over to the truth; amounts that add up (`quantity.additive`) are asked about together, others
 * as a ratio; a difference (linear scale) shows in the quantity's unit. */
export function compareText(hint: CompareHint, quantity: Pick<Quantity, "label" | "short" | "unit" | "prefixed" | "additive">, label: (id: Slug) => string, text: CourseText, locale: CourseLocale): string {
  const swapped = (hint.factor ?? 1) < 1 || (hint.difference ?? 0) < 0;
  const large = label(swapped ? hint.other : hint.item);
  const small = label(swapped ? hint.item : hint.other);
  const named = hintTerm(quantity, locale);
  const under = hint.verdict === "under";
  if (hint.verdict === "reversed") return text("course.task.higher", { larger: large, smaller: small, quantity: named });
  if (hint.difference !== undefined) {
    const difference = formatQuantity(Math.abs(hint.difference), quantity, locale);
    return text(under ? "course.task.aboveUnder" : "course.task.aboveOver", { large, small, difference, quantity: named });
  }
  const factor = swapped ? 1 / (hint.factor ?? 1) : (hint.factor ?? 1);
  const toward = under ? "down" : "up";
  if (quantity.additive) return text(under ? "course.task.sumUnder" : "course.task.sumOver", { count: formatCount(factor, locale, toward), small, large, quantity: named });
  return text(under ? "course.task.ratioUnder" : "course.task.ratioOver", { large, times: formatTimes(factor, locale, toward), small, quantity: named });
}

/** 💡️ A hint beside what it is about, `id` for the controls it describes: the question mark in its circle (shown, not
 * spoken) and the question, marked by kind for the styles. */
export function HintNote(props: { readonly id: string; readonly kind: Hint["kind"]; readonly children: string }): ReactElement {
  return (
    <span id={props.id} className="course-hint" data-hint={props.kind}>
      <span className="course-hint-symbol" aria-hidden="true">
        {HINT_SYMBOL}
      </span>
      <span className="course-hint-question">{props.children}</span>
    </span>
  );
}

/** 🔑️ What makes a hint the same hint on the next render: everything its question says. */
function hintKey(hint: Hint): string {
  switch (hint.kind) {
    case "compare":
      return `compare:${hint.dimension ?? ""}:${hint.item}:${hint.other}:${hint.factor ?? ""}:${hint.difference ?? ""}:${hint.verdict}`;
    case "profile":
      return `profile:${hint.item}:${hint.category}:${hint.axis}:${hint.other ?? ""}:${hint.above ?? ""}`;
    case "group":
      return `group:${hint.item}:${hint.other}:${hint.together}`;
    case "category":
      return `category:${hint.item}:${hint.category}`;
  }
}

/** 📣️ The polite announcement of the hints that appeared while the task was shown — once, when they appear: a single
 * new hint by its question (`say`), several only by their count, since their questions stand beside their items; the
 * hints a task already has when it is shown are on screen and not announced. */
export function useHintAnnouncement(hints: readonly Hint[], say: (hint: Hint) => string, text: CourseText): Announcement {
  const { announcement, announce } = useAnnouncement();
  const seen = useRef<ReadonlySet<string> | undefined>(undefined);
  const latest = useRef({ hints, say, text });
  latest.current = { hints, say, text };
  const signature = hints.map(hintKey).join("|");
  useEffect(() => {
    const before = seen.current;
    const now = latest.current.hints;
    seen.current = new Set(now.map(hintKey));
    if (before === undefined) return;
    const fresh = now.filter((hint) => !before.has(hintKey(hint)));
    if (fresh.length === 1) announce(latest.current.say(fresh[0]!));
    else if (fresh.length > 1) announce(latest.current.text("course.task.hints", { count: fresh.length }));
  }, [signature, announce]);
  return announcement;
}
