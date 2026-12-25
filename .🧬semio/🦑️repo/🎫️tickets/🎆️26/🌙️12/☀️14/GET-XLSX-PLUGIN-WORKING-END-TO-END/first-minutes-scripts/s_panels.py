exec(open("apply.py", encoding="utf-8").read())
C = I + "🎛️control-port/container.tsx"
edit(C, 'import type { MouseEventHandler, ReactNode } from "react";', 'import { createContext, type MouseEventHandler, type ReactNode } from "react";')
edit(C, '/** 🪢️ A container whose children are bordered controls or fields is one shared-border row: no gap, no padding, one hairline between children. */', '''/** 🧰️ Whether a node lies in a compact panel: a scrolling form, the settings region a window puts beside its content. */
export const CompactPanelContext = createContext(false);

/** 📏️ A compact panel takes at most a quarter of the window and scrolls inside; its rows wrap and its fields share a line where the width allows. */
export const COMPACT_PANEL_CLASS = "max-h-[25dvh] w-full shrink-0 border-b border-border text-xs [&_[data-shared-border-cells][data-orientation=horizontal]]:!flex-wrap [&_[data-panel-field]]:basis-44 [&_[data-panel-field]]:grow";

/** 🪢️ A container whose children are bordered controls or fields is one shared-border row: no gap, no padding, one hairline between children. */''')
edit(C, '''  const orientation = record.layout.kind === "stack" && record.layout.axis === "horizontal" ? "horizontal" : "vertical";
''', '''  const orientation = record.layout.kind === "stack" && record.layout.axis === "horizontal" ? "horizontal" : "vertical";
  if (component.role === "form" && record.layout.kind === "scroll") {
    return (
      <CompactPanelContext.Provider value={true}>
        <div {...dataAttrs} {...aria} style={style} role="form" aria-label={record.accessibility.label ?? (component.label ? wireLabel(component.label) : undefined)} id={id} data-compact-panel="" data-ui-node-id={record.id} data-ui-node-key={record.key} className={COMPACT_PANEL_CLASS}>{describedBy}{children}</div>
      </CompactPanelContext.Provider>
    );
  }
''')
T = I + "🧱️node-tree/🟦️.tsx"
edit(T, 'import { UiContainerFrame, type UiContainerFrameProps } from "../🎛️control-port/container.tsx";', 'import { CompactPanelContext, UiContainerFrame, type UiContainerFrameProps } from "../🎛️control-port/container.tsx";')
edit(T, 'nodeDomId, uiChildReactKeys, uiNodeDomId, uiSiblingReactKeys } from "../🪪️stable-dom-ids/🟦️.ts";', 'controlDomId, nodeDomId, uiChildReactKeys, uiNodeDomId, uiSiblingReactKeys } from "../🪪️stable-dom-ids/🟦️.ts";')
edit(T, '''  const revealPending = useOperationRevealPending(record.key);
  const childIds = record.children ?? [];''', '''  const revealPending = useOperationRevealPending(record.key);
  const compact = useContext(CompactPanelContext);
  const closeLabel = useLabel("ui.common.close");
  const childIds = record.children ?? [];''')
edit(T, '''    <DismissibleRegion focus={typeof args?.focus === "string" ? args.focus : undefined} serial={typeof args?.serial === "number" ? args.serial : undefined} dismiss={() => dispatchTrigger(context, record, "abort")}>
      {framed}''', '''    <DismissibleRegion focus={typeof args?.focus === "string" ? args.focus : undefined} serial={typeof args?.serial === "number" ? args.serial : undefined} dismiss={() => dispatchTrigger(context, record, "abort")}>
      {compact ? (
        <div data-panel-close="" className="sticky top-0 z-10 flex justify-end ui-surface">
          <Button icon={resolveControlIconNode("x")} text={closeLabel} onClick={() => dispatchTrigger(context, record, "abort")} />
        </div>
      ) : null}
      {framed}''')
edit(T, '''/** 🌳️ Renders one record's component, recursing into children via {@link UiNodeView}''', '''/** 🏷️ An input or select of a compact panel under the visible words it is named by; anywhere else, and inside a field that labels it, the control alone. */
function PanelField({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const compact = useContext(CompactPanelContext);
  const label = record.accessibility.label;
  const view = <OrdinaryControlView record={record} context={context} />;
  if (!compact || !label || context.field) return view;
  return (
    <div data-panel-field="" data-shared-border-cell="" className="flex min-w-0 flex-col px-single py-1">
      <label htmlFor={controlDomId(context, record)} title={label} className="truncate text-2xs text-muted-foreground">{label}</label>
      {view}
    </div>
  );
}

/** 🌳️ Renders one record's component, recursing into children via {@link UiNodeView}''')
edit(T, '''    case "button":
    case "input":
    case "select":
    case "toggle":''', '''    case "input":
    case "select":
      return <PanelField record={record} context={controls ?? documentControlContext(context)} />;
    case "button":
    case "toggle":''')
