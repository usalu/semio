/** 🧱️ Container presentation borrows a record and rendered children without owning their source. */
import type { MouseEventHandler, ReactNode } from "react";
import { CardStack, Field, OverviewCard, SharedBorderRow, SharedBorderRowCell, borderElementClass, cn, overviewCardChipClass } from "@semio-tech/ui-react";
import type { UiNodeRecord, Component } from "../../../../../../../../🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts";
import { accessibilityAriaProps, layoutSpecStyle, styleSpecDataAttributes } from "../📐️layout-accessibility/🟦️.tsx";
import { activityBorderClass } from "../🔤️display-views/🟦️.tsx";
import { wireLabel } from "../🌉️scene-host-contract/🟦️.ts";

export interface UiContainerFrameProps {
  readonly record: UiNodeRecord;
  readonly id: string;
  readonly children: ReactNode;
  readonly controlId?: string | null;
  readonly selected?: boolean;
  readonly hovered?: boolean;
  readonly onActivate?: MouseEventHandler<HTMLDivElement>;
  readonly onPointerEnter?: () => void;
  readonly onPointerLeave?: () => void;
  readonly row?: boolean;
}

/** 🪢️ A container whose children are bordered controls or fields is one shared-border row: no gap, no padding, one hairline between children. */
export function UiContainerFrame({ record, id, children, controlId, selected, hovered, onActivate, onPointerEnter, onPointerLeave, row }: UiContainerFrameProps) {
  const component = record.component as Extract<Component, { type: "container" }>;
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, id);
  const style = layoutSpecStyle(record.layout);
  const dataAttrs = styleSpecDataAttributes(record.style);
  const wraps = record.layout.kind === "stack" && record.layout.axis === "horizontal" && record.layout.wrap;
  const growsVertically = record.layout.kind === "stack" && record.layout.axis === "vertical" && record.layout.grow;
  const rowStyle = { ...style, gap: 0, padding: 0, flexWrap: wraps ? ("wrap" as const) : ("nowrap" as const), alignItems: "stretch", minHeight: growsVertically ? 0 : "min-content" };
  const presenceState = hovered ? "hover" : selected ? "active" : undefined;
  const orientation = record.layout.kind === "stack" && record.layout.axis === "horizontal" ? "horizontal" : "vertical";
  if (component.role === "section" || component.role === "group") {
    const title = component.label ? wireLabel(component.label) : undefined;
    return (
      <SharedBorderRow as="section" id={id} orientation="vertical" data-ui-node-id={record.id} data-ui-node-key={record.key} data-ui-axis="vertical" aria-labelledby={title ? `${id}.title` : undefined} data-shared-border-state={presenceState} onPointerEnter={onPointerEnter} onPointerLeave={onPointerLeave}>
        {title ? <SharedBorderRowCell><h2 className="text-base font-semibold" id={`${id}.title`}>{title}</h2></SharedBorderRowCell> : null}
        {describedBy}
        {children}
      </SharedBorderRow>
    );
  }
  if (component.role === "cardStack") return <CardStack {...dataAttrs} {...aria} id={id} data-ui-node-id={record.id} data-ui-node-key={record.key}>{describedBy}{children}</CardStack>;
  if (component.role === "card") {
    const title = component.label ? wireLabel(component.label) : "";
    const footer = component.description ? wireLabel(component.description) : null;
    return <OverviewCard as="section" slot="ui-card" headingId={`${id}.title`} icon={null} title={title} footerRight={footer ? <span className={overviewCardChipClass}>{footer}</span> : undefined} flush data={{ "data-ui-node-id": String(record.id), "data-ui-node-key": record.key }}>{describedBy}{children}</OverviewCard>;
  }
  if (component.role === "field") return <Field {...dataAttrs} {...aria} data-ui-node-id={record.id} data-ui-node-key={record.key} style={rowStyle} id={id} controlId={controlId} label={component.label ?? ""} description={component.description ?? undefined} required={component.required ?? undefined} error={component.error ?? undefined}>{describedBy}{children}</Field>;
  if (row && !onActivate) return <SharedBorderRow data-ui-axis={orientation} style={rowStyle} orientation={orientation} wrap={wraps} {...dataAttrs} {...aria} aria-label={record.accessibility.label ?? (component.role === "form" ? component.label ?? undefined : undefined)} role={component.role === "form" ? "form" : component.role === "toolbar" ? "toolbar" : undefined} id={id} data-ui-node-id={record.id} data-ui-node-key={record.key} data-activity={record.activity} className={activityBorderClass(record)} data-shared-border-state={presenceState} aria-busy={record.activity === "loading" || record.activity === "waiting" || undefined}>{describedBy}{children}</SharedBorderRow>;
  return <div data-ui-axis={record.layout.kind === "stack" ? orientation : undefined} style={style} {...dataAttrs} {...aria} aria-label={record.accessibility.label ?? (component.role === "form" ? component.label ?? undefined : undefined)} role={onActivate ? "button" : component.role === "form" ? "form" : component.role === "toolbar" ? "toolbar" : undefined} id={id} data-ui-node-id={record.id} data-ui-node-key={record.key} data-activity={record.activity} {...(onActivate || presenceState ? { "data-shared-border-frame": "", "data-shared-border-state": presenceState, "data-shared-border-edges": onActivate ? undefined : "" } : {})} className={cn(activityBorderClass(record), onActivate && cn(borderElementClass, "border cursor-pointer"))} aria-busy={record.activity === "loading" || record.activity === "waiting" || undefined} onClick={onActivate}>{describedBy}{children}</div>;
}
