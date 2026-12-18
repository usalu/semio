/** 🧱️ The cards of the quiz's screens in the semio idiom: the overview tile (an `OverviewCard`), the page header (the title chip of its frame), the card's actions (footer chips), the section cell and the page frame (one frame with a scrolling body and the neighbours as footer chips), and the course icons, glyphs and labels every card shares. Nothing here draws a border, radius or shadow of its own: frames, chips and hairlines are the design system's.
 *
 * @see ../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🃏️OverviewCard/🟦️.tsx — the card every tile is
 * @see ../../../../../../../🧬️schema/🎨️design-tokens/🔣️.json — the tokens every size reads
 * @see https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html — why every action is at least 48 px high on touch
 */

import { createContext, useContext, useState, type HTMLAttributes, type ReactElement, type ReactNode, type Ref } from "react";
import { createPortal } from "react-dom";
import { CardStack, Icon, OverviewCard, Progress, Scrollable, WindowChrome, cn, overviewCardChipClass, type IconName } from "@semio-tech/ui-react/chrome";
import type { Icon as QuizIcon, Motion, TaskKind } from "@semio-tech/course";
import { CELL } from "../🎚️controls/🟦️.tsx";

/** 🧲️ The label of a title as something the pet of `topic` may try to steal; a card without a topic keeps its label. */
function stealable(topic: string | undefined, label: ReactNode): ReactNode {
  return topic === undefined ? label : <span data-pet-prop={topic} className="inline-block">{label}</span>;
}

/** 🪪️ The glyph of a title chip: an icon name as a catalog icon, anything else as given. */
function chipIcon(icon: IconName | ReactNode): ReactNode {
  return typeof icon === "string" ? <Icon icon={icon as IconName} size={20} className="shrink-0" /> : icon;
}

const PageTitleContext = createContext<HTMLElement | null | undefined>(undefined);

/** 🏷️ The title of a page: the glyph and the page's heading (the one `h1` of a screen; `focusable` makes it a focus
 * target) as the title chip of the page frame it stands in, the one-line caption as the first text of the page and
 * the actions after it. Outside a {@link PageFrame} it is the same chip row in the flow of its screen. */
export function PageHeader(props: {
  readonly icon: IconName | ReactNode;
  readonly title: ReactNode;
  readonly caption?: ReactNode;
  readonly actions?: ReactNode;
  readonly headingLevel?: 1 | 2;
  readonly focusable?: boolean;
  readonly className?: string;
  readonly id?: string;
  readonly headingRef?: Ref<HTMLHeadingElement>;
}): ReactElement {
  const slot = useContext(PageTitleContext);
  const Heading = `h${props.headingLevel ?? 1}` as const;
  const chip = (
    <>
      {chipIcon(props.icon)}
      <Heading id={props.id} ref={props.headingRef} tabIndex={props.focusable ? -1 : undefined} className="course-page-title">{props.title}</Heading>
    </>
  );
  const text = props.caption === undefined && props.actions === undefined ? null : (
    <div className="course-page-lead">
      {props.caption === undefined ? null : <p className="course-page-caption">{props.caption}</p>}
      {props.actions === undefined ? null : <div className="course-page-actions">{props.actions}</div>}
    </div>
  );
  if (slot === undefined) {
    return (
      <header data-slot="course-card-title-chip" data-chip-size="prominent" className={cn("course-page-header", props.className)}>
        <div data-window-frame-chip data-chip-size="prominent" className="course-page-chip">{chip}</div>
        {text}
      </header>
    );
  }
  return (
    <>
      {slot === null ? null : createPortal(chip, slot)}
      {text}
    </>
  );
}

/** 🃏️ One card, as an overview tile (`layout` "tile": an `OverviewCard` whose title chip carries the glyph, the title as `h2` and an optional status adornment, whose body is the summary and the preview — cells of one shared-border column —, and whose footer chips are the actions; never taller than its content) or as the top of a page (`layout` "page": the same card with the prominent title chip; the default when `headingLevel` is 1). `card` names its place for styles and
 * tests, `anchor` the presence landmark cursors are relative to. A tile of the overview opens its page: its title is a
 * link to `href` (the keyboard and assistive-technology way) whose box stretches over the whole tile, and an ordinary
 * primary click on it opens the page through `onOpen` and writes the link's hash; a pointer click anywhere but on a
 * control also calls `onOpen`. `topic` names what the card is about for the pets (`data-pet-topic`) and makes the title a
 * thing the pet of that topic may try to steal (`data-pet-prop`). `lead` is media above the summary (a clip's poster),
 * edge to edge; `locked` marks a tile that is not open yet (its footer chip says when, its ink stays at full contrast)
 * and `compact` leaves out the summary space. A `flush` card has no body padding: its children are
 * {@link CardSection}s and other cells separated by hairlines. The `children` are the preview unless `preview` is given. */
export function CourseCard(props: {
  readonly id: string;
  readonly card: string;
  readonly layout?: "page" | "tile";
  readonly anchor?: string;
  readonly topic?: string;
  readonly href?: string;
  readonly onOpen?: () => void;
  readonly revealed?: boolean;
  readonly icon: ReactNode;
  readonly title: ReactNode;
  readonly status?: ReactNode;
  readonly summary?: ReactNode;
  readonly preview?: ReactNode;
  readonly lead?: ReactNode;
  readonly caption?: ReactNode;
  readonly headingLevel?: 1 | 2 | 3;
  readonly headingRef?: Ref<HTMLHeadingElement>;
  readonly focusableHeading?: boolean;
  readonly footerLeft?: ReactNode;
  readonly footerRight?: ReactNode;
  readonly className?: string;
  readonly bodyClassName?: string;
  readonly flush?: boolean;
  readonly span?: "wide" | "last";
  readonly locked?: boolean;
  readonly compact?: boolean;
  readonly chipSize?: "default" | "prominent";
  readonly children?: ReactNode;
}): ReactElement {
  const { onOpen } = props;
  const level = props.headingLevel ?? 2;
  const layout = props.layout ?? (level === 1 ? "page" : "tile");
  const body = props.preview ?? props.children;
  const cells = props.lead !== undefined || props.summary !== undefined || props.caption !== undefined;
  const flush = props.flush === true || (layout === "tile" && cells);
  const data = { "data-card": props.card, "data-presence-anchor": props.anchor, "data-pet-topic": props.topic, "data-revealed": props.revealed ? "" : undefined, "data-layout": layout, "data-flush": props.flush ? "" : undefined, "data-span": props.span, "data-locked": props.locked ? "" : undefined, "data-compact": props.compact ? "" : undefined, "data-href": props.href === undefined ? undefined : "" };
  const title = stealable(props.topic, props.href === undefined || layout === "page" ? props.title : (
    <a
      href={props.href}
      className="course-card-link"
      onClick={(event) => {
        if (onOpen === undefined || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        onOpen();
      }}
    >
      {props.title}
    </a>
  ));
  const card = (
    <OverviewCard
      as="section"
      slot="course-card"
      headingId={props.id}
      headingLevel={level}
      headingRef={props.headingRef}
      focusableHeading={props.focusableHeading}
      icon={chipIcon(props.icon)}
      title={title}
      titleAdornment={props.status === undefined ? undefined : <span className="course-card-status">{props.status}</span>}
      footerLeft={props.footerLeft}
      footerRight={props.footerRight}
      flush={flush}
      chipSize={props.chipSize ?? "prominent"}
      className={cn(layout === "page" ? "course-card-page" : "course-tile", props.className)}
      bodyClassName={props.bodyClassName === undefined ? undefined : cn(flush ? "p-0" : "p-double", props.bodyClassName)}
      data={data}
    >
      {props.lead === undefined ? null : <div {...CELL} className="course-tile-lead">{props.lead}</div>}
      {props.caption === undefined ? null : <p {...CELL} className="course-page-caption course-pad-cell">{props.caption}</p>}
      {props.summary === undefined ? null : <p {...CELL} className="course-tile-summary course-pad-cell">{props.summary}</p>}
      {body}
    </OverviewCard>
  );
  if (onOpen === undefined) return card;
  return (
    <div
      className="contents"
      onClick={(event) => {
        if (!(event.target instanceof Element) || event.target.closest(CONTROLS) === null) onOpen();
      }}
    >
      {card}
    </div>
  );
}

/** 📏️ A progress cell: the framework's `Progress` (native `progress`, square ends) with its accessible label and, when `valueText` is given, the visible count. */
export function ProgressLine(props: { readonly value: number; readonly max: number; readonly label: string; readonly valueText?: string; readonly className?: string }): ReactElement {
  return <Progress label={props.label} value={props.value} max={Math.max(props.max, 1)} valueText={props.valueText} className={props.className} />;
}

/** 🧱️ A section of a flush card: a cell with the card's padding and a column of children, set off from its neighbours by the card's single hairline. */
export function CardSection(props: { readonly className?: string; readonly children: ReactNode } & Pick<HTMLAttributes<HTMLDivElement>, "id" | "role" | "aria-live">): ReactElement {
  const { className, children, ...rest } = props;
  return (
    <div {...rest} {...CELL} className={cn("course-section course-pad-cell", className)}>
      {children}
    </div>
  );
}

const CONTROLS = "a, button, summary, input, select, textarea, label";

/** 🧭️ The pages beside the one a frame shows, in reading order, and the way to open one. */
export interface PageSiblings {
  readonly previous?: { readonly page: string; readonly title: string };
  readonly next?: { readonly page: string; readonly title: string };
  readonly open: (page: string) => void;
  readonly previousLabel: (title: string) => string;
  readonly nextLabel: (title: string) => string;
  readonly label: string;
}

/** 🧭️ What a frame shows at its end as the way on: provided by the overview around every page it renders. */
export const PageSiblingsContext = createContext<PageSiblings | null>(null);

function neighbourChip(siblings: PageSiblings, target: { readonly page: string; readonly title: string }, direction: "previous" | "next"): ReactElement {
  return (
    <a
      key={direction}
      href={`#${target.page}`}
      data-direction={direction}
      onClick={(event) => {
        if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        siblings.open(target.page);
      }}
      className={cn(overviewCardChipClass, "course-page-next-link")}
    >
      {direction === "previous" ? <Icon icon="chevron-left" size={16} className="shrink-0" /> : null}
      <span className="course-page-next-label">{direction === "previous" ? siblings.previousLabel(target.title) : siblings.nextLabel(target.title)}</span>
      {direction === "next" ? <Icon icon="chevron-right" size={16} className="shrink-0" /> : null}
    </a>
  );
}

/** 📄️ A page behind a tile of the overview: one frame that fills its pane, with the page's title as the title chip, a body that scrolls on its own and holds {@link PageHeader}'s caption and the cards as one column of abutting cards, `overlay` lying over that column and scrolling with it (the others on this page), and the neighbours of the page in reading order as the footer chips of the frame (previous at the start, next at the end). */
export function PageFrame(props: { readonly page: string; readonly overlay?: ReactNode; readonly children: ReactNode }): ReactElement {
  const siblings = useContext(PageSiblingsContext);
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  const previous = siblings?.previous === undefined ? undefined : neighbourChip(siblings, siblings.previous, "previous");
  const next = siblings?.next === undefined ? undefined : neighbourChip(siblings, siblings.next, "next");
  return (
    <PageTitleContext.Provider value={slot}>
      <div data-page={props.page} className="course-page-frame relative h-full min-h-0 w-full text-foreground">
        <WindowChrome
          active={false}
          chipSize="prominent"
          stackSlot="course-page-stack"
          stackClassName="h-full w-full"
          titleChips={<span ref={setSlot} data-slot="course-card-title-chip" className="course-page-chip" />}
          footerLeftChips={previous}
          footerRightChips={next}
          body={
            <Scrollable data-course-page-body="" viewportClassName="min-h-full">
              <CardStack className="course-page-column min-h-full">
                {props.children}
                {props.overlay}
              </CardStack>
            </Scrollable>
          }
        />
      </div>
    </PageTitleContext.Provider>
  );
}

/** 🔣️ A course icon beside a title or a label. */
export function CardIcon(props: { readonly icon: IconName }): ReactElement {
  return <Icon icon={props.icon} size={20} className="shrink-0 text-muted-foreground" />;
}

/** 🔡️ `emoji` asking for text presentation: every emoji variation selector (VS16) becomes the text one (VS15), so a
 * sequence such as ❄️ renders from the monochrome emoji face like 🔥 and 🧲 instead of falling back to a colour font. */
export function textPresentation(emoji: string): string {
  return emoji.replaceAll("️", "︎");
}

/** 😀️ An emoji shown as a glyph of the monochrome emoji face (text presentation, `font-variant-emoji: text`), playing
 * `motion` as a microanimation when its host is hovered or tapped and the learner allows it ({@link ICON_HOSTS}). */
export function Glyph(props: { readonly emoji: string; readonly className?: string; readonly motion?: Motion }): ReactElement {
  return (
    <span aria-hidden="true" className={cn("course-glyph shrink-0", props.className)} data-motion={props.motion}>
      {textPresentation(props.emoji)}
    </span>
  );
}

/** 🖥️ What an icon plays for: its host — the element it stands in (marked `data-icon-host`: a chip, a row, a value
 * card, a bin's heading, a task button) or the title chip of its card. Hosts never nest. A pointer that hovers a host
 * (desktop) or a keyboard focus on or inside it loops its icons; a tap on it (tablet, phone) plays them once. */
export const ICON_HOSTS = '[data-icon-host], [data-slot="course-card-title-chip"]';

/** ⏱️ One loop of an icon's microanimation, the length of a tap's play. */
export const ICON_LOOP_MS = 3200;

const tapped = new WeakMap<Element, ReturnType<typeof setTimeout>>();

/** 👆️ Plays the icons of the host a touch or pen pointer went down on once, from the start even when they still play;
 * a mouse plays them by hovering instead. */
export function playTappedIcons(target: EventTarget | null, pointerType: string): void {
  if (pointerType === "mouse" || !(target instanceof Element)) return;
  const host = target.closest(ICON_HOSTS);
  if (host === null || host.querySelector(".course-glyph[data-motion]") === null) return;
  clearTimeout(tapped.get(host));
  host.removeAttribute("data-icon-tapped");
  void host.getBoundingClientRect();
  host.setAttribute("data-icon-tapped", "");
  tapped.set(
    host,
    setTimeout(() => host.removeAttribute("data-icon-tapped"), ICON_LOOP_MS),
  );
}

/** 🗂️ The icon of each task kind in its card's title chip. */
export const TASK_KIND_ICONS: { readonly [K in TaskKind]: IconName } = { classification: "layout-grid", sorting: "list", matching: "link" };

/** 🖼️ The icon of a task in its title chip: the task's own emoji playing its microanimation, else the icon of its kind. */
export function TaskGlyph(props: { readonly task: { readonly kind: TaskKind; readonly icon?: QuizIcon } }): ReactElement {
  const { kind, icon } = props.task;
  return icon === undefined ? <CardIcon icon={TASK_KIND_ICONS[kind]} /> : <Glyph emoji={icon.emoji} motion={icon.motion} className="text-sm" />;
}

/** 🏷️ A label with the icon of what it names before it: an item, a category, a value card of a dimension or a task.
 * Without an icon it is the label alone. The element it stands in is its host ({@link ICON_HOSTS}). The glyph is not
 * spoken; the label keeps naming the element. */
export function IconLabel(props: { readonly icon: QuizIcon | undefined; readonly children: ReactNode }): ReactElement {
  const { icon } = props;
  return (
    <>
      {icon === undefined ? null : <Glyph emoji={icon.emoji} motion={icon.motion} className="course-label-icon" />}
      {props.children}
    </>
  );
}
