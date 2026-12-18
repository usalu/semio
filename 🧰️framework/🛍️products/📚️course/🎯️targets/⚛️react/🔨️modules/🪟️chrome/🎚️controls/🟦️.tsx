/** 🎚️ The controls of the quiz's screens in the semio idiom: shared-border cells, buttons, notices, empty states, row lists and the modal dialog. Everything is the framework's (`Button`, `SharedBorderRow`, `Scrollable`, `Surface`); this sheet adds only what the course needs on top — the marker constants, the button variants as `data-variant`, and the dialog's focus and scroll discipline.
 *
 * @see https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html — why actions are at least 24 px tall
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ — the modal dialog
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/alert/ — the notice
 */

import { useEffect, useLayoutEffect, useRef, useState, type HTMLAttributes, type ReactElement, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { ButtonGroup, ButtonGroupItem, Icon, Scrollable, SharedBorderRow, SharedBorderRowCell, Surface, cn, sharedBorderlessBoxProps, useSharedBorderFrameRef, type IconName } from "@semio-tech/ui-react/chrome";
import type { CourseText } from "../../🌐️i18n/🟦️.ts";

/** 🧩️ The attributes that make an element a cell of a shared-border group (its single divider lies after it, none
 * after the last) and the group whose cells follow each other in a column; every divider is the one the design system's
 * `shared-border` rules draw, never a border of the cell itself.
 * @see ../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css — the shared-border rules */
export const CELL = { "data-shared-border-cell": "" } as const;
export const GROUP = { "data-shared-border-group": "", "data-orientation": "vertical" } as const;
export const FRAME = { "data-shared-border-frame": "" } as const;
export const ROW = { "data-shared-border-group": "", "data-shared-border-cell": "" } as const;

/** 📚️ A list whose rows share their dividers: single hairlines between the rows, none after the last. `framed` gives the
 * list its own outline, shared with whatever lies against it (the design system's compositor attaches it); an unframed
 * list lies flush in a frame that already has one, such as a flush card, whose edges its outer rows coincide with, and is
 * a cell of that frame's group itself.
 * Its rows are {@link CELL}s (`<li>`) that carry their own padding. */
export function RowList(props: { readonly as?: "ul" | "ol"; readonly framed?: boolean; readonly className?: string; readonly children: ReactNode } & Pick<HTMLAttributes<HTMLElement>, "id" | "tabIndex" | "aria-label" | "aria-labelledby" | "aria-busy" | "onBlur">): ReactElement {
  const { as: Tag = "ul", framed = false, className, children, ...rest } = props;
  const ref = useSharedBorderFrameRef<HTMLElement>();
  return (
    <Tag
      {...rest}
      role="list"
      ref={framed ? ref : undefined}
      {...(framed ? { "data-shared-border-frame": "", "data-shared-border-edges": "top right bottom left", "data-orientation": "vertical" } : { ...GROUP, ...CELL })}
      className={cn("m-0 flex min-w-0 list-none flex-col p-0", className)}
    >
      {children}
    </Tag>
  );
}

/** 🎨️ How a button reads: the one main action of a view is `primary` (the accent background), the others `secondary`;
 * `tertiary` has no frame of its own, `danger` is a secondary whose words are in the destructive ink and `danger-fill`
 * the confirmation of a destructive action, tinted. */
export type ButtonVariant = "primary" | "secondary" | "tertiary" | "danger" | "danger-fill";

/** 🔘️ A button of the course as the framework's `Button` cell: the icon before its label, which wraps instead of
 * overflowing when a translation or the learner's text size makes it longer than its room, secondary unless `primary` or
 * another `variant`. It is always a cell of the enclosing group and shares its dividers; the group decides how wide it is. */
export function BodyButton(props: { readonly icon: IconName; readonly onClick: () => void; readonly disabled?: boolean; readonly primary?: boolean; readonly variant?: ButtonVariant; readonly autofocus?: boolean; readonly className?: string; readonly type?: "button" | "submit"; readonly describedBy?: string; readonly children: ReactNode }): ReactElement {
  const variant = props.variant ?? (props.primary ? "primary" : "secondary");
  return (
    <ButtonGroup {...CELL} className={cn("course-button h-auto min-h-0 w-auto", props.className)}>
      <ButtonGroupItem
        type={props.type ?? "button"}
        icon={props.icon}
        variant={variant === "tertiary" ? "ghost" : "default"}
        disabled={props.disabled}
        aria-describedby={props.describedBy}
        onClick={props.onClick}
        data-variant={variant}
        data-autofocus={props.autofocus ? "" : undefined}
        className={cn("h-auto min-h-[var(--course-touch,1.8rem)] min-w-0 flex-1 flex-row-reverse items-center justify-center gap-single px-double py-single text-center text-[length:var(--course-meta-size,var(--text-sm))] whitespace-normal",)}
      >
        <span className="min-w-0 [overflow-wrap:anywhere]">{props.children}</span>
      </ButtonGroupItem>
    </ButtonGroup>
  );
}

/** 🔗️ A link as a cell beside {@link BodyButton}s: the same cell, icon and wrapping label, a native anchor. `download` offers the file under that name, `external` opens another site in a tab of its own that gets neither the page nor its address. */
export function BodyLink(props: { readonly icon: IconName; readonly href: string; readonly download?: string; readonly external?: boolean; readonly primary?: boolean; readonly label?: string; readonly children: ReactNode }): ReactElement {
  return (
    <a
      {...CELL}
      href={props.href}
      download={props.download}
      target={props.external ? "_blank" : undefined}
      rel={props.external ? "noopener noreferrer" : undefined}
      aria-label={props.label}
      data-variant={props.primary ? "primary" : "secondary"}
      className="course-link flex min-h-[var(--course-touch,1.8rem)] min-w-0 flex-1 flex-row-reverse items-center justify-center gap-single px-double py-single text-center text-[length:var(--course-meta-size,var(--text-sm))] text-foreground no-underline"
    >
      <Icon icon={props.icon} size={20} className="shrink-0" />
      <span className="min-w-0 [overflow-wrap:anywhere]">{props.children}</span>
    </a>
  );
}

/** 🔗️ A link that is a whole row of a flush card, like a `row` {@link BodyButton}: a cell as wide as the card whose
 * dividers are the card's single ones. `download` offers the file under that name, `external` opens another site in a
 * tab of its own that gets neither the page nor its address. */
export function RowLink(props: { readonly icon: IconName; readonly href: string; readonly download?: string; readonly external?: boolean; readonly primary?: boolean; readonly label?: string; readonly children: ReactNode }): ReactElement {
  return (
    <a
      href={props.href}
      download={props.download}
      target={props.external ? "_blank" : undefined}
      rel={props.external ? "noopener noreferrer" : undefined}
      aria-label={props.label}
      {...CELL}
      data-variant={props.primary ? "primary" : "secondary"}
      data-layout="row"
      className="course-link flex min-h-[var(--course-touch,1.8rem)] w-full min-w-0 flex-row-reverse items-center justify-end gap-single px-double py-single text-[length:var(--course-meta-size,var(--text-sm))] text-foreground no-underline"
    >
      <Icon icon={props.icon} size={20} className="shrink-0" />
      <span className="min-w-0 [overflow-wrap:anywhere]">{props.children}</span>
    </a>
  );
}

/** 🚫️ What went wrong: the sentence in the learner's language and, apart, the proctor's own words (English, from the
 * wire) for whoever has to look into it. */
export interface Problem {
  readonly message: string;
  readonly detail?: string;
}

/** 🎭️ The tone of a {@link Notice}. */
export type NoticeTone = "info" | "warning" | "danger" | "success";

const NOTICE_ICONS: { readonly [T in NoticeTone]: IconName } = { info: "info", warning: "triangle-alert", danger: "triangle-alert", success: "check" };

/** 📣️ A notice as one frame of cells: the glyph and the words, then the `action` as a row of cells. The tone shows in the
 * ink of the glyph and the border of a danger, never in a filled block; a warning or a danger is announced at once
 * (`alert`), the others politely (`status`). A `cell` notice is a row of a flush card and a `band` notice lies across the
 * page under the navbar, closed by its bottom line only.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/alert/ */
export function Notice(props: { readonly tone: NoticeTone; readonly icon?: IconName; readonly children: ReactNode; readonly action?: ReactNode; readonly id?: string; readonly className?: string; readonly cell?: boolean; readonly band?: boolean }): ReactElement {
  return (
    <SharedBorderRow
      orientation="vertical"
      framed={!props.cell}
      edges={props.band ? ["bottom"] : undefined}
      tone={props.tone === "danger" ? "destructive" : "default"}
      id={props.id}
      role={props.tone === "info" || props.tone === "success" ? "status" : "alert"}
      {...(props.cell ? CELL : undefined)}
      data-tone={props.tone}
      data-band={props.band ? "" : undefined}
      className={cn("course-notice", props.className)}
    >
      <SharedBorderRowCell className="items-start gap-double px-double py-double">
        <Icon icon={props.icon ?? NOTICE_ICONS[props.tone]} size={20} className="course-notice-icon shrink-0" />
        <div className="course-notice-body flex min-w-0 flex-1 flex-col gap-single text-[length:var(--course-body-size,var(--text-base))] [overflow-wrap:anywhere]">{props.children}</div>
      </SharedBorderRowCell>
      {props.action === undefined ? null : (
        <SharedBorderRow framed={false} wrap className="course-notice-action">
          {props.action}
        </SharedBorderRow>
      )}
    </SharedBorderRow>
  );
}

/** 🕳️ What a list or a page shows while it holds nothing: a frame of cells — the glyph with the title, one sentence and an
 * optional action — as tall as its content. */
export function EmptyState(props: { readonly icon: IconName; readonly title: ReactNode; readonly children?: ReactNode; readonly action?: ReactNode }): ReactElement {
  return (
    <SharedBorderRow orientation="vertical" className="course-empty">
      <SharedBorderRowCell className="gap-double px-double py-double">
        <Icon icon={props.icon} size={24} className="shrink-0 text-muted-foreground" />
        <p className="course-empty-title m-0 text-[length:var(--course-body-size,var(--text-base))]">{props.title}</p>
      </SharedBorderRowCell>
      {props.children === undefined ? null : (
        <SharedBorderRowCell className="px-double py-double">
          <p className="course-empty-text m-0 text-[length:var(--course-meta-size,var(--text-sm))] text-muted-foreground">{props.children}</p>
        </SharedBorderRowCell>
      )}
      {props.action === undefined ? null : (
        <SharedBorderRow framed={false} wrap>
          {props.action}
        </SharedBorderRow>
      )}
    </SharedBorderRow>
  );
}

/** 📓️ A {@link Problem} as a {@link Notice}: the sentence, the technical detail collapsed and marked as English, and what
 * the learner can do about it (`children`) as its actions. A `cell` note is a row of a flush card, a `band` note lies
 * across the page under the navbar; the tone is a danger unless the problem is only a warning. */
export function ProblemNote(props: { readonly problem: Problem; readonly text: CourseText; readonly id?: string; readonly className?: string; readonly cell?: boolean; readonly band?: boolean; readonly tone?: "warning" | "danger"; readonly children?: ReactNode }): ReactElement {
  const { problem, text } = props;
  return (
    <Notice tone={props.tone ?? "danger"} id={props.id} cell={props.cell} band={props.band} className={cn("course-alert", props.className)} action={props.children}>
      <p className="course-notice-message m-0">{problem.message}</p>
      {problem.detail === undefined ? null : (
        <details className="course-notice-detail text-[length:var(--course-meta-size,var(--text-sm))] text-muted-foreground">
          <summary {...sharedBorderlessBoxProps} className="cursor-pointer">{text("course.app.details")}</summary>
          <code lang="en" className="course-name block">
            {problem.detail}
          </code>
        </details>
      )}
    </Notice>
  );
}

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
function holdPageScroll(host: HTMLElement, backdrop: HTMLElement | null): () => void {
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
  const snap = nodes.map((el) => [el, el.scrollTop, el.scrollLeft] as const);
  return () => {
    for (const [el, top, left] of snap) {
      if (el.scrollTop !== top) el.scrollTop = top;
      if (el.scrollLeft !== left) el.scrollLeft = left;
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
    const onScroll = (): void => {
      if (holding) return;
      holding = true;
      restore();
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
                    <Scrollable className="course-dialog-scroll" viewportClassName="min-h-0 overscroll-contain">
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
