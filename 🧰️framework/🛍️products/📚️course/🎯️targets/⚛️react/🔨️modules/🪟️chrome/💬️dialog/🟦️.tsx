/** 💬️ The modal dialog of the quiz's screens, apart from the other controls: the application starts without it.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ */
import { useEffect, useLayoutEffect, useRef, useState, type ReactElement, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { ButtonGroup, ButtonGroupItem, Scrollable, SharedBorderRow, SharedBorderRowCell, Surface, cn } from "@semio-tech/ui-react/chrome";
import { CELL, GROUP } from "../🔢️values/🟦️.ts";

const FOCUSABLE = "button:not([disabled]), a[href], summary, input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";

function focusables(dialog: HTMLElement): HTMLElement[] {
  return [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)];
}

/** 🎯 Focus `el` and leave every scroll offset alone. The browser's default scrolls the focused control into view,
 * which is what slides the page up under a window and leaves it on empty space once the window closes.
 * @see https://html.spec.whatwg.org/multipage/interaction.html#dom-focusoptions-preventscroll */
function focusHeld(el: HTMLElement | null | undefined): void {
  el?.focus({ preventScroll: true });
}

/** 📌 The scroll offsets of the window and of the page under a dialog, put back after a focus change. The dialog's own
 * body is left free to scroll when the window is taller than the screen. */
function holdPageScroll(host: HTMLElement, backdrop: HTMLElement | null): (scrolled?: EventTarget | null) => void {
  const nodes: HTMLElement[] = [];
  const seen = new Set<HTMLElement>();
  const add = (el: HTMLElement | null): void => {
    if (el === null || seen.has(el) || (backdrop !== null && (el === backdrop || backdrop.contains(el)))) return;
    seen.add(el);
    nodes.push(el);
  };
  add(document.scrollingElement instanceof HTMLElement ? document.scrollingElement : null);
  add(document.documentElement);
  let node: HTMLElement | null = host;
  while (node !== null) {
    add(node);
    node = node.parentElement;
  }
  for (const el of host.querySelectorAll<HTMLElement>("*")) add(el);
  const snap = new Map(nodes.map((el) => [el, [el.scrollTop, el.scrollLeft] as const]));
  const putBack = (el: HTMLElement): void => {
    const held = snap.get(el);
    if (held === undefined) return;
    const [top, left] = held;
    if (el.scrollTop !== top) el.scrollTop = top;
    if (el.scrollLeft !== left) el.scrollLeft = left;
  };
  return (scrolled) => {
    if (scrolled === undefined) for (const el of snap.keys()) putBack(el);
    else {
      const el = scrolled instanceof Document ? scrolled.scrollingElement : scrolled;
      if (el instanceof HTMLElement) putBack(el);
    }
  };
}

/** 💬️ A modal dialog over the whole client as one frame on the dialog surface: the title chip row (the icon, the title
 * and, when `closeLabel` names it, a close cell), the body in a `Scrollable` and the actions as one row of cells,
 * `footerLeft` before `footerRight`. It asks a question that needs an answer (`alertdialog`) or shows a notice to read
 * (`dialog`); from tablet width it stands centred in the window, 44 rem wide (an alert 28 rem, a `wide` one 56 rem), on a
 * phone it lies against the bottom, left and right edges of the screen. It is rendered as the last child of the client's
 * root, so the root's language and styles apply and everything else of the client is inert while it shows; focus goes to
 * its `data-autofocus` control (again whenever `focusKey` changes), Tab stays inside from wherever focus is, Escape calls
 * `onEscape`, and closing returns focus to the control that opened it. The page keeps its scroll. A click inside it never
 * reaches the card it was opened from. A `flush` body holds cells of the dialog's own group.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ */
export function Dialog(props: {
  readonly id: string;
  readonly role: "dialog" | "alertdialog";
  readonly icon: ReactNode;
  readonly title: string;
  readonly describedBy: string;
  readonly onEscape: () => void;
  readonly closeLabel?: string;
  readonly focusKey?: string;
  readonly observed?: boolean;
  readonly locale?: string;
  readonly wide?: boolean;
  readonly flush?: boolean;
  readonly footerLeft?: ReactNode;
  readonly footerRight?: ReactNode;
  readonly children: ReactNode;
}): ReactElement {
  const [origin, setOrigin] = useState<HTMLSpanElement | null>(null);
  const [opener] = useState<Element | null>(() => (typeof document === "undefined" ? null : document.activeElement));
  const backdrop = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDivElement>(null);
  const escape = useRef(props.onEscape);
  escape.current = props.onEscape;
  const host = origin === null ? null : (origin.closest<HTMLElement>(".course-app") ?? origin.ownerDocument.body);

  useLayoutEffect(() => {
    if (host === null || props.observed) return;
    const restore = holdPageScroll(host, backdrop.current);
    const silenced = [...host.children].filter((sibling) => sibling !== backdrop.current && !sibling.hasAttribute("inert"));
    focusHeld(dialog.current?.querySelector<HTMLElement>("[data-autofocus]"));
    for (const sibling of silenced) sibling.setAttribute("inert", "");
    restore();
    let holding = false;
    const onScroll = (event: Event): void => {
      if (holding) return;
      holding = true;
      restore(event.target);
      holding = false;
    };
    document.addEventListener("scroll", onScroll, true);
    return () => {
      document.removeEventListener("scroll", onScroll, true);
      const putBack = holdPageScroll(host, backdrop.current);
      for (const sibling of silenced) sibling.removeAttribute("inert");
      if (opener instanceof HTMLElement && opener.isConnected) focusHeld(opener);
      putBack();
    };
  }, [host, opener, props.observed]);

  useLayoutEffect(() => {
    if (host === null || props.observed) return;
    const restore = holdPageScroll(host, backdrop.current);
    focusHeld(dialog.current?.querySelector<HTMLElement>("[data-autofocus]"));
    restore();
  }, [host, props.focusKey, props.observed]);

  useEffect(() => {
    if (host === null || props.observed) return;
    const onKey = (event: KeyboardEvent): void => {
      const within = dialog.current;
      if (within === null) return;
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        escape.current();
        return;
      }
      if (event.key !== "Tab") return;
      const stops = focusables(within);
      const first = stops[0];
      const last = stops[stops.length - 1];
      const active = document.activeElement;
      const outside = active === null || !within.contains(active);
      if (event.shiftKey && (outside || active === first)) {
        event.preventDefault();
        focusHeld(last);
      } else if (!event.shiftKey && (outside || active === last)) {
        event.preventDefault();
        focusHeld(first);
      }
    };
    document.addEventListener("keydown", onKey, true);
    return () => document.removeEventListener("keydown", onKey, true);
  }, [host, props.observed]);

  const footer = props.footerLeft === undefined && props.footerRight === undefined ? null : (
    <SharedBorderRow framed={false} wrap className="course-dialog-actions">
      {props.footerLeft}
      {props.footerRight}
    </SharedBorderRow>
  );
  return (
    <>
      <span ref={setOrigin} hidden />
      {host === null
        ? null
        : createPortal(
            <div ref={backdrop} data-course-dialog="" data-level="dialog" data-observed-dialog={props.observed ? "" : undefined} className={cn("course-backdrop fixed inset-0 z-50 flex items-end justify-center md:items-center", props.observed && "pointer-events-none")} onClick={(event) => event.stopPropagation()}>
              <Surface level="dialog" fill="surface" ref={dialog} role={props.role} lang={props.locale ?? origin?.closest<HTMLElement>("[lang]")?.lang} aria-modal={props.observed ? undefined : true} aria-labelledby={props.id} aria-describedby={props.describedBy} data-wide={props.wide ? "" : undefined} className={cn("course-dialog flex min-h-0 flex-col", props.observed && "pointer-events-auto")}>
                <SharedBorderRow orientation="vertical" className="min-h-0 flex-1">
                  <SharedBorderRow framed={false} as="header" className="course-dialog-head">
                    <SharedBorderRowCell className="min-w-0 flex-1 gap-double px-double py-single">
                      <span className="course-dialog-icon flex shrink-0 text-muted-foreground" aria-hidden="true">{props.icon}</span>
                      <h2 id={props.id} className="course-dialog-title m-0 min-w-0 text-[length:var(--course-section-size,1rem)] font-normal [overflow-wrap:anywhere]">{props.title}</h2>
                    </SharedBorderRowCell>
                    {props.closeLabel === undefined ? null : (
                      <ButtonGroup className="course-dialog-close" {...CELL}>
                        <ButtonGroupItem type="button" icon="x" aria-label={props.closeLabel} onClick={props.onEscape} className="min-h-[var(--course-touch,1.8rem)] min-w-[var(--course-touch,1.8rem)]" />
                      </ButtonGroup>
                    )}
                  </SharedBorderRow>
                  <SharedBorderRowCell className="min-h-0 flex-1 items-stretch p-0">
                    <Scrollable className="course-dialog-scroll overscroll-contain" viewportClassName="min-h-0">
                      <div {...(props.flush ? { ...GROUP } : undefined)} className={cn("course-dialog-body flex flex-col text-[length:var(--course-body-size,var(--text-base))]", props.flush ? "" : "gap-double p-double")}>
                        {props.children}
                      </div>
                    </Scrollable>
                  </SharedBorderRowCell>
                  {footer}
                </SharedBorderRow>
              </Surface>
            </div>,
            host,
          )}
    </>
  );
}
