/** 🧮️ The tables and blocks of the quiz's screens: marks, missing values, fact lists, the section block, plain lists, tags and the table that folds into records.
 *
 * @see https://www.w3.org/TR/html-aria/#docconformance — the roles the elements have by themselves
 */

import { Children, cloneElement, isValidElement, useLayoutEffect, useRef, type CSSProperties, type HTMLAttributes, type ReactElement, type ReactNode } from "react";
import { Icon, Scrollable, SharedBorderRow, SharedBorderRowCell, cn, type IconName } from "@semio-tech/ui-react/chrome";

/** ✳️ A symbol that only repeats the word beside it (✓ before "Correct"): shown, never spoken. */
export function Mark(props: { readonly symbol: string }): ReactElement {
  return <span aria-hidden="true">{props.symbol} </span>;
}

/** 🕳️ A cell without a value: a dash to see and the reason to hear. */
export function Missing(props: { readonly label: string }): ReactElement {
  return (
    <>
      <span aria-hidden="true">–</span>
      <span className="sr-only">{props.label}</span>
    </>
  );
}

/** 📋️ A row of short facts in the secondary ink. */
export function Facts(props: { readonly items: readonly ReactNode[] }): ReactElement {
  return (
    <ul role="list" className="course-facts">
      {props.items.map((item, index) => (
        <li key={index}>{item}</li>
      ))}
    </ul>
  );
}

/** 🧱️ A block of a quiz screen: one frame whose cells share a hairline — its heading (`h2` unless `level` says otherwise, `id` for the
 * heading and `aria-labelledby` of the section), an optional line under it and its content. A `flush` block has no padding of its own, so
 * a {@link Rows} list or a table inside it reaches the edges and its rows are the block's. */
export function Block(props: { readonly id?: string; readonly title: ReactNode; readonly icon?: IconName; readonly level?: 2 | 3; readonly caption?: ReactNode; readonly actions?: ReactNode; readonly flush?: boolean; readonly "data-block"?: string; readonly className?: string; readonly children?: ReactNode }): ReactElement {
  const Heading = props.level === 3 ? "h3" : "h2";
  return (
    <SharedBorderRow as="section" orientation="vertical" aria-labelledby={props.id} data-block={props["data-block"]} data-flush={props.flush ? "" : undefined} className={cn("course-block", props.className)}>
      <SharedBorderRowCell as="header" className="course-block-head" data-icon-host="">
        {props.icon === undefined ? null : <Icon icon={props.icon} size="small" className="shrink-0 text-muted-foreground" />}
        <Heading id={props.id} className="course-block-title">
          {props.title}
        </Heading>
        {props.actions === undefined ? null : <div className="course-block-actions">{props.actions}</div>}
      </SharedBorderRowCell>
      {props.caption === undefined ? null : <SharedBorderRowCell as="div" className="course-block-caption">{props.caption}</SharedBorderRowCell>}
      {props.children}
    </SharedBorderRow>
  );
}

/** 💬️ A quiet explanation beside a task: an info mark and its lines in one cell of the frame it stands in. It is no live region, so the lines may change (a count) without being read out. */
export function Aside(props: { readonly children: ReactNode }): ReactElement {
  return (
    <SharedBorderRowCell className="course-aside">
      <span aria-hidden="true" className="course-aside-icon"><Icon icon="info" size="small" /></span>
      <div className="course-aside-body">{props.children}</div>
    </SharedBorderRowCell>
  );
}

/** 📚️ A plain list whose rows are cells of one shared-border group: `as` the list element, its rows the `<li>`s of
 * `.course-row`, each marked as a cell here. */
export function Rows(props: { readonly as?: "ul" | "ol"; readonly className?: string; readonly children: ReactNode } & Pick<HTMLAttributes<HTMLElement>, "id" | "tabIndex" | "aria-label" | "aria-labelledby" | "aria-busy" | "onBlur">): ReactElement {
  const { as: Tag = "ul", className, children, ...rest } = props;
  return (
    <Tag {...rest} role="list" data-shared-border-group="" data-shared-border-cell="" data-orientation="vertical" className={cn("course-rows-list", className)}>
      {Children.map(children, (child) => (isValidElement<HTMLAttributes<HTMLElement>>(child) && child.type === "li" ? cloneElement(child, { "data-shared-border-cell": "" } as HTMLAttributes<HTMLElement>) : child))}
    </Tag>
  );
}

/** 🏷️ A read-only tag: a short fact (challenge, kind, state) as ink after a square mark, never a box and never interactive. `tone` colours its mark and ink. */
export function Tag(props: { readonly tone?: "success" | "danger" | "warning"; readonly icon?: IconName; readonly children: ReactNode; readonly className?: string }): ReactElement {
  return (
    <span data-tone={props.tone} className={cn("course-tag", props.className)}>
      {props.icon === undefined ? null : <span aria-hidden="true" className="inline-flex shrink-0"><Icon icon={props.icon} size="tiny" /></span>}
      {props.children}
    </span>
  );
}

/** 📏️ A progress bar of `value` of `max` steps named by `labelledBy`: a native `progress` with square ends. */
export function Meter(props: { readonly value: number; readonly max: number; readonly labelledBy: string; readonly className?: string }): ReactElement {
  return <progress value={props.value} max={props.max} aria-labelledby={props.labelledBy} className={cn("course-meter", props.className)} />;
}

/** 🗃️ The table role of every part of a table that folds into records where its card is too narrow for its columns
 * (`.course-records` around `.course-fold` or `.course-plot`): a folded part is no table box any more, and with its role
 * spelled out it stays a table, a row, a heading or a cell for assistive technology in every browser.
 * @see https://www.w3.org/TR/html-aria/#docconformance — the roles the elements have by themselves */
export const TABLE = {
  table: { role: "table" },
  group: { role: "rowgroup" },
  row: { role: "row" },
  column: { role: "columnheader", scope: "col" },
  name: { role: "rowheader", scope: "row" },
  cell: { role: "cell" },
} as const;

/** 🗄️ Retains one semantic table in a horizontal `Scrollable` and folds it below its reading tier or whenever its actual columns exceed their frame. */
export function Records(props: { readonly fold: number; readonly children: ReactNode } & Pick<HTMLAttributes<HTMLDivElement>, "className" | "role" | "tabIndex" | "aria-labelledby" | "aria-describedby">): ReactElement {
  const { fold, children, className, ...rest } = props;
  const host = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const frame = host.current;
    const view = frame?.ownerDocument.defaultView;
    if (!frame || !view) return;
    let disposed = false;
    let scheduled: number | undefined;
    let table: HTMLTableElement | null = null;
    let resize: ResizeObserver | undefined;
    const measure = (): void => {
      scheduled = undefined;
      if (disposed) return;
      const next = frame.querySelector<HTMLTableElement>("table.course-fold");
      if (next !== table) {
        if (table) resize?.unobserve(table);
        table = next;
        if (table) resize?.observe(table);
      }
      frame.removeAttribute("data-folded");
      if (!table) return;
      const minimum = view.getComputedStyle(table).getPropertyValue("--course-records-minimum-fold").trim() === "1";
      frame.toggleAttribute("data-folded", minimum || table.scrollWidth > frame.clientWidth);
    };
    const queue = (): void => {
      if (!disposed && scheduled === undefined) scheduled = view.requestAnimationFrame(measure);
    };
    resize = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(queue);
    resize?.observe(frame);
    const content = new MutationObserver(queue);
    content.observe(frame, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["class", "style", "hidden"] });
    const appearance = new MutationObserver(queue);
    for (const element of new Set([frame.ownerDocument.documentElement, frame.ownerDocument.body, frame.closest(".course-app")])) if (element) appearance.observe(element, { attributes: true, attributeFilter: ["class", "style"] });
    const fonts = frame.ownerDocument.fonts;
    fonts?.addEventListener("loadingdone", queue);
    view.addEventListener("resize", queue);
    measure();
    return () => {
      disposed = true;
      if (scheduled !== undefined) view.cancelAnimationFrame(scheduled);
      resize?.disconnect();
      content.disconnect();
      appearance.disconnect();
      fonts?.removeEventListener("loadingdone", queue);
      view.removeEventListener("resize", queue);
    };
  }, [fold]);
  return (
    <Scrollable {...rest} ref={host} orientation="horizontal" className={cn("course-records", className)} style={{ ["--course-fold" as string]: fold } as CSSProperties}>
      {children}
    </Scrollable>
  );
}
