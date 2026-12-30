/** 🧱️ Node rendering and component dispatch: the per-node subscribing view, the component switch and the views that recurse into child nodes (container, tree, table).
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { TreeStatusAnnouncement } from "./📢️status-announcement/🟦️.tsx";
import {
  useCallback,
  useContext,
  Fragment,
  memo,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
  type ReactElement,
  type ReactNode,
  type MouseEvent as ReactMouseEvent
} from "../../⚛️react-port/🟦️.ts";
import { rowActionAdmissionKeyV1 } from "../🎬️row-action-admission/🟦️.ts";
import {
  Tree,
  CATALOGUE_DRAG_MIME,
  borderNormalTopClass,
  catalogueTreeDragController,
  SharedBorderRowCell,
  cn,
  treeRowHeightPx,
  treeWindowDomAttributes,
  treeWindowPathOf,
  treeWindowSpacerRows,
  interactionMergeFromModifiers,
  treeRowAcceptsDrop,
  useLabel,
  type TreeDataActivationContext,
  type TreeDataItem,
  type TreeDataSection,
  type TreeDragAndDropController
} from "@semio-tech/ui-react";
import {
  UiDocumentStore,
  rowActivationBinding,
  useUiDocumentRevision,
  useUiNode,
  type UiDocumentState
} from "../../📃️UiDocumentStore/🟦️.tsx";
import { type Component, type UiNodeId, type UiNodeRecord, type UiValue } from "@semio-tech/framework";
import { interactionDomainSelectionV1, leftoverItemSelectedV1, leftoverSelectionOverlayV1, subscribeInteractionSelectionV1, subscribeLeftoverSelectionV1 } from "../🗺️element-host-registry/🟦️.ts";
import { tableCellPickV1 } from "../📊️table-window/table-cell-pick.ts";
import { GuestDocumentWindowContext } from "../🧭️local-document-owner/🟦️.ts";
import { type UiPresenceOverlayValue, usePresenceOverlayEntry, useUiPresenceOverlay } from "../👥️presence-overlay/🟦️.ts";
import { TREE_ROW_REORDER_MIME, treeSectionsDragMime } from "../🌲️tree-panel-boundary/🟦️.ts";
import { OPERATION_PROGRESS_GROUP_KEY, OperationRevealDelayContext, type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { layoutSpecStyle } from "../📐️layout-accessibility/🟦️.tsx";
import { dispatchTrigger, resolveControlIconNode } from "../⚡️action-dispatch/🟦️.tsx";
import {
  activityBorderClass,
  ExtensionView,
  ImageView,
  interpretUiNodeBusyShell,
  KeyValueListView,
  ProgressView,
  TextView,
  UnknownComponentView
} from "../🔤️display-views/🟦️.tsx";
import { OrdinaryControlView } from "../🎛️control-port/🟦️.tsx";
import { documentControlContext, hoverPreviewEvents, type UiControlContext } from "../🎛️control-port/🟦️.ts";
import { UiContainerFrame, type UiContainerFrameProps } from "../🎛️control-port/container.tsx";
import { fieldControlAssociation } from "../🎛️control-port/label-target.ts";
import {
  collectTreeItemControls,
  collectTreeItems,
  collectTreeSectionRows,
  TREE_ROW_TONE_CLASSES,
  treeRowStandsForControl,
  treeStatusSection,
  type TreeWalkNode
} from "../🌳️tree-walk/🟦️.ts";
import { treeRowPressV1 } from "../👆️row-press/🟦️.ts";
import { beginTreeWalkV1, createTreeRowReuseV1, endTreeWalkV1, reuseTreeRowV1 } from "../♻️tree-row-reuse/🟦️.ts";
import { nodeDomId, uiChildReactKeys, uiNodeDomId, uiSiblingReactKeys } from "../🪪️stable-dom-ids/🟦️.ts";
import {
  dispatchTreePick,
  registerTreeWalkRow,
  treePickIntentInputV1,
  TABLE_COLUMN_WINDOW_WIDTH_PX,
  treeDomIdFromOpenStateIdV1,
  type TreeWalkContextV1,
  useTreeWindowContext,
  createTreeRevealV1,
  useTreeWindowObserver
} from "../🪟️tree-windows/🟦️.ts";
import { type RowActionAdmissionControllerV1, rowTreeActions, TableRowActionButton, useRowActionAdmissionV1 } from "../🧾️row-actions/🟦️.tsx";
import { SurfaceView } from "../🖼️surface-views/🟦️.tsx";
import { useTreeRowContextMenu } from "../🖱️tree-menu/🟦️.tsx";
import {
  tableWindowColumnTemplate,
  tableWindowNextColumnV1,
  tableWindowNextRowV1,
  tableWindowScrollLeftForColumnV1,
  tableWindowScrollTopForRowV1,
  tableWindowStepCellV1,
  tableWindowViewportCapRowsV1,
  tablePickRectangleV1,
  type TablePickCellV1
} from "../📊️table-window/🟦️.ts";

//#region 🔖️UiInterpreter
//#region ComponentRenderers
const FRAMED_CONTROL_TYPES: ReadonlySet<string> = new Set(["button", "input", "select", "toggle", "numberStepper", "iconSelect"]);

/** 🪢️ True when a container renders as one shared-border row: a section, group or field, or a stack that directly holds a bordered control or such a row.
 * A stack that holds a surface never does, so the surface keeps its element (and its canvas) while rows come and go beside it. */
export function containerIsRow(state: UiDocumentState, record: UiNodeRecord): boolean {
  const component = record.component;
  if (component.type !== "container" || (record.bindings ?? []).some(binding => binding.trigger === "activate")) return false;
  const children = record.children ?? [];
  if (component.role === "section" || component.role === "group" || component.role === "field") return true;
  if (children.some(id => state.nodes.get(id)?.component.type === "surface")) return false;
  return record.layout.kind === "stack" && children.some(id => { const child = state.nodes.get(id); return child !== undefined && childIsFramed(state, child); });
}

function childIsFramed(state: UiDocumentState, record: UiNodeRecord): boolean {
  const component = record.component;
  if (component.type === "toggle") return component.appearance !== "checkbox";
  return component.type === "table" || FRAMED_CONTROL_TYPES.has(component.type) || containerIsRow(state, record);
}

type RecordViewProps = { readonly store: UiDocumentStore; readonly record: UiNodeRecord; readonly context: UiInterpreterContext };

function SingleControlField({ store, context, frame, childId, field }: Omit<RecordViewProps, "record"> & {
  readonly frame: Omit<UiContainerFrameProps, "children">;
  readonly childId: UiNodeId;
  readonly field: Extract<Component, { type: "container" }>;
}) {
  const child = useUiNode(store, childId);
  const relation = child ? fieldControlAssociation(documentControlContext(context), field, frame.id, child) : undefined;
  const content = child && child.component.type !== "separator" ? <Fragment key={child.key || child.id}>{renderComponent(store, child, context, relation?.context)}</Fragment> : null;
  return <UiContainerFrame {...frame} controlId={relation?.target ?? null}>{content && child && !childIsFramed(store.getState(), child) ? <SharedBorderRowCell>{content}</SharedBorderRowCell> : content}</UiContainerFrame>;
}

function hoverPreviewHandlers(context: UiInterpreterContext, record: UiNodeRecord) {
  return hoverPreviewEvents(record, input => dispatchTrigger(context, record, "hoverPreview", input));
}

/** ⏳️ Whether a node is still inside its reveal grace period: only an operation's progress group has one, counted from the moment it first mounts. */
function useOperationRevealPending(key: string): boolean {
  const delay = useContext(OperationRevealDelayContext);
  const graced = OPERATION_PROGRESS_GROUP_KEY.test(key) && delay > 0;
  const [revealed, setRevealed] = useState(false);
  useEffect(() => {
    if (!graced || revealed) return;
    const timer = setTimeout(() => setRevealed(true), delay);
    return () => clearTimeout(timer);
  }, [graced, revealed, delay]);
  return graced && !revealed;
}

function ContainerView({ store, record, context }: RecordViewProps) {
  const presence = usePresenceOverlayEntry(record.key);
  const revealPending = useOperationRevealPending(record.key);
  const childIds = record.children ?? [];
  const state = store.getState();
  const row = containerIsRow(state, record);
  const activate = (record.bindings ?? []).some(binding => binding.trigger === "activate");
  const frame: Omit<UiContainerFrameProps, "children"> = {
    record, id: nodeDomId(store, record, context.domScope), row, selected: presence.selected, hovered: record.style.highlighted || presence.hovered || presence.previewed,
    ...hoverPreviewHandlers(context, record),
    onActivate: activate ? event => { event.stopPropagation(); dispatchTrigger(context, record, "activate"); } : undefined,
  };
  if (record.component.type === "container" && record.component.role === "field" && childIds.length === 1) {
    return <SingleControlField store={store} context={context} frame={frame} field={record.component} childId={childIds[0]!} />;
  }
  if (revealPending) return null;
  const keys = uiChildReactKeys(state, childIds);
  const children = childIds.map((id, index) => {
    const view = <UiNodeView key={keys[index]} store={store} id={id} context={context} />;
    if (!row) return view;
    const child = state.nodes.get(id);
    if (child === undefined || child.component.type === "separator") return null;
    return child.layout.kind === "scroll" || childIsFramed(state, child) ? view : <SharedBorderRowCell key={keys[index]}>{view}</SharedBorderRowCell>;
  });
  return <UiContainerFrame {...frame}>{children}</UiContainerFrame>;
}

//#region Tree
/** 🌲️ One tree row's inline controls, reconciled on {@link uiSiblingReactKeys} like every other
 * sibling run — a row's control renumbers with the body exactly as its owning surface does. */
function renderTreeItemControls(store: UiDocumentStore, controls: readonly UiNodeRecord[], context: UiInterpreterContext): readonly ReactElement[] {
  const keys = uiSiblingReactKeys(controls);
  return controls.map((child, index) => <UiNodeView key={keys[index]} store={store} id={child.id} context={context} />);
}

const treeRowRecords = new WeakMap<object, Map<string, UiNodeRecord>>();

const NO_TREE_PRESENCE: NonNullable<ReturnType<UiPresenceOverlayValue["byKey"]["get"]>> = {};

export function treeItemToTreeData(store: UiDocumentStore, state: UiDocumentState, node: TreeWalkNode, context: UiInterpreterContext, overlay: UiPresenceOverlayValue, leftoverIds?: readonly string[], walk?: TreeWalkContextV1, parentWindowPath?: string, rowAdmission?: RowActionAdmissionControllerV1, blockContent = false): TreeDataItem {
  const { record, props } = node;
  const windowPath = props.window ? treeWindowPathOf(parentWindowPath, record.key) : undefined;
  const domId = uiNodeDomId(state.surface, windowPath ?? record.key, record.id);
  registerTreeWalkRow(walk, windowPath ?? record.key, domId);
  if (walk?.keysByDomId) (treeRowRecords.get(walk.keysByDomId) ?? treeRowRecords.set(walk.keysByDomId, new Map()).get(walk.keysByDomId)!).set(domId, record);
  const presenceEntry = overlay.byKey.get(record.key);
  const presence = presenceEntry ?? NO_TREE_PRESENCE;
  const activateBinding = rowActivationBinding(record);
  const sectionRow = record.component.type === "treeSection";
  const childItems = sectionRow ? collectTreeSectionRows(state, record.children ?? []) : collectTreeItems(state, record.children ?? []);
  const contentRecords: UiNodeRecord[] = [];
  const inlineRecords = collectTreeItemControls(state, record.children ?? []).filter(child => !sectionRow || child.component.type !== "treeSection");
  const nested = inlineRecords.some(child => child.component.type === "treeSection");
  const controlRecords = inlineRecords.filter(child => {
    const contained = child.component.type === "container" ? child.children : undefined;
    const visual = contained?.some(id => state.nodes.get(id)?.component.type === "surface");
    const prose = contained !== undefined && contained.length > 1 && contained.every(id => state.nodes.get(id)?.component.type === "text");
    const block = blockContent && (child.component.type === "table" || child.component.type === "container");
    const content = nested || child.component.type === "surface" || child.component.type === "image" || visual || prose || block;
    if (content) contentRecords.push(child);
    return !content;
  });
  const granularity = typeof props.granularity === "string" && props.granularity.length > 0 ? props.granularity : undefined;
  if (granularity && walk?.pick) walk.pickTargets?.set(domId, { key: record.key, granularity });
  const items = childItems.length > 0 ? childItems.map((child) => treeItemToTreeData(store, state, child, context, overlay, leftoverIds, walk, windowPath ?? parentWindowPath, rowAdmission, blockContent)) : undefined;
  const selected = granularity && walk?.domainSelection ? walk.domainSelection.has(record.key) : props.selected === true || Boolean(presence.selected) || leftoverItemSelectedV1(record.key, leftoverIds);
  const build = (): TreeDataItem => {
    const activatableControl = activateBinding ? undefined : controlRecords.find((child) => !child.disabled && (child.bindings ?? []).some((b) => b.trigger === "activate") && treeRowStandsForControl(child, props.label));
    const hover = hoverPreviewHandlers(context, record);
    const childContext = { ...context, domScope: domId, windowPath: windowPath ?? parentWindowPath ?? context.windowPath };
    const content = contentRecords.length ? <>{renderTreeItemControls(store, contentRecords, childContext)}</> : undefined;
    const pickClick = granularity && walk?.pick ? (event: ReactMouseEvent, activation: TreeDataActivationContext) => dispatchTreePick(context, walk, record.key, granularity, event, activation) : undefined;
    const actions = rowTreeActions(record, props, context, rowAdmission);
    const activate = (event: ReactMouseEvent, activation: TreeDataActivationContext) => {
      const toggle = actions?.find((action) => action.pressed !== undefined && !action.disabled);
      const press = treeRowPressV1(event, pickClick !== undefined, toggle !== undefined);
      if (press === "pick") pickClick!(event, activation);
      else if (press === "toggle") toggle!.onClick();
      else dispatchTrigger(context, record, "activate");
    };
    return {
      id: domId,
      window: props.window ?? undefined,
      windowKey: record.key || undefined,
      windowPath,
      label: props.label,
      ariaLabel: record.accessibility.label ?? undefined,
      className: record.style.tone === undefined ? undefined : TREE_ROW_TONE_CLASSES[record.style.tone],
      description: [props.description, ...(presence.notes ?? [])].filter((line): line is string => typeof line === "string" && line !== "").join(" · ") || undefined,
      icon: props.icon ? resolveControlIconNode(props.icon, 12) : undefined,
      defaultOpen: props.defaultOpen ?? (contentRecords.length > 0 || undefined),
      isSelected: selected,
      isHighlighted: record.style.highlighted || presence.hovered || presence.previewed || undefined,
      loading: record.activity === "loading",
      waiting: record.activity === "waiting",
      isHidden: props.dimmed ?? undefined,
      disabled: record.disabled || undefined,
      draggable: props.draggable ?? undefined,
      rename: treeRowRenameV1(context, record),
      onDropData: record.bindings?.some(binding => binding.trigger === "drop") && !record.disabled ? data => { void dispatchTrigger(context, record, "drop", data); } : undefined,
      dragData: props.dragData ? (Object.fromEntries(Object.entries(props.dragData).filter((entry): entry is [string, string] => entry[1] !== undefined)) as Record<string, string>) : undefined,
      control: controlRecords.length > 0 && controlRecords.length !== (activatableControl ? 1 : 0) ? <>{renderTreeItemControls(store, controlRecords.filter((child) => child !== activatableControl), childContext)}</> : undefined,
      content: content && hover.onPointerEnter ? <div {...hover}>{content}</div> : content,
      windowContentRows: props.window && contentRecords.length > 0 ? contentRecords.length : undefined,
      items,
      onClick: record.disabled ? undefined : activateBinding ? activate : (pickClick ?? (activatableControl ? () => dispatchTrigger(context, activatableControl, "activate") : undefined)),
      ...hover,
      actions,
    };
  };
  const reuse = walk?.reuse;
  if (!reuse) return build();
  const controlGrandchildren = controlRecords.flatMap((child) => child.component.type === "container" ? (child.children ?? []).map((id) => state.nodes.get(id)) : []);
  return reuseTreeRowV1(reuse, domId, [record, props, presenceEntry, selected, parentWindowPath, blockContent, controlRecords.length, ...controlRecords, contentRecords.length, ...contentRecords, ...controlGrandchildren, items?.length ?? 0, ...(items ?? [])], build);
}

/** ✏️ A row with a `commit` binding renames inline: the binding's `value` argument is the stored name, the typed one replaces it. */
function treeRowRenameV1(context: UiInterpreterContext, record: UiNodeRecord): TreeDataItem["rename"] {
  const binding = record.bindings?.find((candidate) => candidate.trigger === "commit");
  if (!binding || record.disabled) return undefined;
  const stored = (binding.args as { readonly value?: unknown } | null | undefined)?.value;
  return { value: typeof stored === "string" ? stored : "", commit: (name) => void dispatchTrigger(context, record, "commit", name) };
}

const noSubscription = () => () => undefined;
const zeroRevision = () => 0;

/** 🌲️ `Tree` that renders only when one of its props changed, so a walk that reused every section costs the shell nothing. */
const StableTree = memo(Tree as unknown as (props: Parameters<typeof Tree>[0]) => ReactElement);

function sameOpenStatesV1(left: Readonly<Record<string, boolean>> | undefined, right: Readonly<Record<string, boolean>> | undefined): boolean {
  if (left === right) return true;
  if (left === undefined || right === undefined) return false;
  const keys = Object.keys(left);
  return keys.length === Object.keys(right).length && keys.every((key) => left[key] === right[key]);
}

function TreeView({ store, record, context: outerContext, detached = false }: { readonly store: UiDocumentStore; readonly record: UiNodeRecord; readonly context: UiInterpreterContext; readonly detached?: boolean }) {
  const treePick = useMemo((): UiInterpreterContext["treePick"] => {
    if (detached && outerContext.treePick) return outerContext.treePick;
    const binding = (record.bindings ?? []).find((candidate) => candidate.trigger === "activate");
    return binding ? { record, binding, domain: (record.component as Extract<Component, { type: "tree" }>).interactionDomain ?? null } : undefined;
  }, [detached, outerContext, record]);
  const context = useMemo(() => (treePick === outerContext.treePick ? outerContext : { ...outerContext, treePick }), [outerContext, treePick]);
  const revision = useUiDocumentRevision(store);
  const rowAdmission = useRowActionAdmissionV1(context);
  const overlay = useUiPresenceOverlay();
  const leftover = useSyncExternalStore(subscribeLeftoverSelectionV1, leftoverSelectionOverlayV1, leftoverSelectionOverlayV1);
  const leftoverIds = leftover?.ids;
  const pickDomain = (record.component as Extract<Component, { type: "tree" }>).interactionDomain ?? (detached ? treePick?.domain : undefined) ?? null;
  const domainIds = useSyncExternalStore(subscribeInteractionSelectionV1, () => (pickDomain === null ? null : interactionDomainSelectionV1(pickDomain)), () => null);
  const windows = useTreeWindowContext();
  const openRevision = useSyncExternalStore(windows?.subscribe ?? noSubscription, windows?.revision ?? zeroRevision, zeroRevision);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const reuseRef = useRef<ReturnType<typeof createTreeRowReuseV1> | null>(null);
  const previousWalkRef = useRef<{ readonly sections: TreeDataSection[]; readonly walk: TreeWalkContextV1 } | null>(null);
  const domainSelectionSet = useMemo(() => (domainIds === null ? undefined : new Set(domainIds)), [domainIds]);
  const walked = useMemo((): { readonly sections: TreeDataSection[]; readonly walk: TreeWalkContextV1 } => {
    void revision;
    const state = store.getState();
    const reuse = reuseRef.current ??= createTreeRowReuseV1();
    beginTreeWalkV1(reuse, [store, record, detached, context, rowAdmission, windows]);
    const walk: TreeWalkContextV1 = {
      openStates: windows?.openStates,
      domOpenStates: {},
      keysByDomId: reuse.keysByDomId,
      pick: treePick,
      pickTargets: reuse.pickTargets,
      domainSelection: domainSelectionSet,
      reuse,
    };
    const sectionRecords = detached ? [record] : (record.children ?? []).map((id) => state.nodes.get(id)).filter((r): r is UiNodeRecord => !!r && r.component.type === "treeSection");
    const sections = sectionRecords.map((sectionRecord) => {
      const sectionProps = (sectionRecord.component.type === "treeSection" ? sectionRecord.component : { label: "", defaultOpen: true }) as Extract<Component, { type: "treeSection" }>;
      const items = sectionRecord.component.type === "treeSection" ? collectTreeSectionRows(state, sectionRecord.children ?? []) : collectTreeItems(state, [sectionRecord.id]);
      const windowPath = sectionProps.window ? treeWindowPathOf(context.windowPath, sectionRecord.key) : undefined;
      const domId = uiNodeDomId(state.surface, windowPath ?? sectionRecord.key, sectionRecord.id);
      registerTreeWalkRow(walk, windowPath ?? sectionRecord.key, domId);
      const rows = items.map((item) => treeItemToTreeData(store, state, item, context, overlay, leftoverIds, walk, windowPath, rowAdmission, detached));
      return reuseTreeRowV1(reuse, domId, [sectionRecord, sectionProps, windowPath, rows.length, ...rows], (): TreeDataSection => ({
        id: domId,
        window: sectionProps.window ?? undefined,
        windowKey: sectionRecord.key || undefined,
        windowPath,
        label: sectionProps.label ?? "",
        defaultOpen: sectionProps.defaultOpen ?? undefined,
        loading: sectionRecord.activity === "loading",
        waiting: sectionRecord.activity === "waiting",
        items: rows,
      }));
    });
    endTreeWalkV1(reuse);
    const previous = previousWalkRef.current;
    const domOpenStates = previous !== null && sameOpenStatesV1(previous.walk.domOpenStates, walk.domOpenStates) ? previous.walk.domOpenStates : walk.domOpenStates;
    const unchanged = previous !== null && previous.sections.length === sections.length && previous.sections.every((section, index) => section === sections[index]) && domOpenStates === previous.walk.domOpenStates && previous.walk.pick?.record === walk.pick?.record;
    const next = unchanged ? previous : { sections, walk: domOpenStates === walk.domOpenStates ? walk : { ...walk, domOpenStates } };
    previousWalkRef.current = next;
    return next;
  }, [store, record, detached, revision, context, treePick, overlay, leftoverIds, domainSelectionSet, windows, openRevision, rowAdmission]);
  const sections = walked.sections;
  const keysByDomId = walked.walk.keysByDomId;
  const handleOpenStateChange = useCallback((stateId: string, open: boolean) => windows?.setOpen(keysByDomId?.get(treeDomIdFromOpenStateIdV1(stateId)) ?? stateId, open), [windows, keysByDomId]);
  useTreeWindowObserver(rootRef, windows, revision, store);
  const revealRef = useRef<ReturnType<typeof createTreeRevealV1> | null>(null);
  const reveal = revealRef.current ??= createTreeRevealV1();
  useEffect(() => {
    const root = rootRef.current;
    if (!root) return;
    const cancel = () => reveal.cancel();
    const events = ["wheel", "pointerdown", "keydown", "touchstart"] as const;
    for (const event of events) root.addEventListener(event, cancel, { passive: true, capture: true });
    return () => {
      for (const event of events) root.removeEventListener(event, cancel, true);
    };
  }, [reveal]);
  useEffect(() => {
    reveal.selected(domainIds);
    if (rootRef.current) reveal.reveal(rootRef.current);
  }, [reveal, domainIds, sections]);
  const dropBinding = (record.bindings ?? []).find((b) => b.trigger === "drop");
  const rowReorderMime = useMemo(() => dropBinding && treeSectionsDragMime(sections, mime => mime === TREE_ROW_REORDER_MIME), [dropBinding, sections]);
  const catalogueMime = useMemo(() => treeSectionsDragMime(sections, mime => mime === CATALOGUE_DRAG_MIME), [sections]);
  const dragController: TreeDragAndDropController | undefined = useMemo(() => {
    if (rowReorderMime) {
      return {
        rowReorderMime,
        handleDrop: async ({ data, target, targetKind, dropPosition }) => {
          if (targetKind !== "item" || !("dragData" in target && target.dragData?.[rowReorderMime]) || !target.windowKey || !treeRowAcceptsDrop(target.dragData, rowReorderMime, dropPosition)) return;
          const encoded = data[rowReorderMime] ?? data[Object.keys(data).find((kind) => kind.startsWith("application/x-semio-") && kind !== CATALOGUE_DRAG_MIME && kind !== "application/x-semio-tree-section-reorder") ?? ""];
          if (!encoded) return;
          let payload: UiValue;
          try {
            payload = JSON.parse(encoded);
          } catch {
            return;
          }
          if (!payload || typeof payload !== "object" || Array.isArray(payload)) return;
          await dispatchTrigger(context, record, "drop", { ...payload, targetId: target.windowKey, dropPosition });
        },
      };
    }
    const catalogue = catalogueMime ? catalogueTreeDragController(catalogueMime) : undefined;
    if (!dropBinding && !catalogue) return undefined;
    return {
      ...(catalogue ?? {}),
      ...(dropBinding ? { handleDrop: () => dispatchTrigger(context, record, "drop")?.then(() => undefined) } : {}),
    };
  }, [record, context, dropBinding, rowReorderMime, catalogueMime]);
  const ownsScroll = record.layout.kind === "scroll";
  const rowMenu = useTreeRowContextMenu(context, () => (keysByDomId ? treeRowRecords.get(keysByDomId) : undefined), pickDomain, domainIds ?? []);
  return (
    <div onContextMenu={rowMenu.onContextMenu} onKeyDown={rowMenu.onKeyDown} ref={rootRef} data-ui-node-id={record.id} data-ui-node-key={record.key} className={ownsScroll ? "min-h-0 min-w-0 flex-1" : "contents"} style={ownsScroll ? layoutSpecStyle(record.layout) : undefined}>
      {sections.length > 0 ? null : <TreeStatusAnnouncement text={treeStatusSection(store, record).label} busy={record.activity === "loading" || record.activity === "waiting"} />}
      <StableTree
        className={ownsScroll ? "min-h-0 min-w-0" : "min-h-0 min-w-0 flex-1 overflow-auto"}
        label={treeAccessibleName(sections)}
        presentation={(record.component as Extract<Component, { type: "tree" }>).presentation}
        sections={sections.length > 0 ? sections : [treeStatusSection(store, record)]}
        selectionMode={walked.walk.pick ? "multiple" : "single"}
        showLines
        dragAndDropController={dragController}
        sortableSections={false}
        {...(windows ? { openStates: walked.walk.domOpenStates, onOpenStateChange: handleOpenStateChange } : {})}
      />
      {rowMenu.menu}
    </div>
  );
}
//#endregion Tree
//#endregion ComponentRenderers

/** 🏷️ The accessible name of a tree: its section headers' text, joined, so a tree of one "Sheets" section is named "Sheets". */
export function treeAccessibleName(sections: readonly { readonly label?: unknown }[]): string | undefined {
  const names = sections.flatMap(section => (typeof section.label === "string" && section.label.trim() !== "" ? [section.label.trim()] : []));
  return names.length > 0 ? names.join(", ") : undefined;
}

//#region 📊️TableWindow
/** 📊️ One `Component::Table`: a keyboard- and screen-reader-accessible grid whose rows are the host's
 * WINDOW of a logically `window.total`-long row list. It speaks the tree windows' own streaming protocol —
 * the same `data-tree-window-*` stamps, the same spacers, the same {@link useTreeWindowObserver} — so the
 * body's one scheduler asks the guest for exactly the rows the viewport shows, on the same node ledger.
 *
 * ⌨️ One tab stop (the active row). Up/Down, PageUp/PageDown and Home/End move it over the whole logical
 * extent, scrolling rows the host has not streamed yet into view and focusing them the moment they arrive;
 * Enter/Space fire the row's own activation; Right/Left walk the row's actions; Escape returns to the row. */
function TableView({ store, record, context }: { readonly store: UiDocumentStore; readonly record: UiNodeRecord; readonly context: UiInterpreterContext }) {
  const revision = useUiDocumentRevision(store);
  const rowAdmission = useRowActionAdmissionV1(context);
  const windows = useTreeWindowContext();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const focusRowRef = useRef<number | null>(null);
  const focusCellRef = useRef<{ readonly row: number; readonly column: number } | null>(null);
  const anchorRef = useRef<TablePickCellV1 | null>(null);
  const dragRef = useRef<{ last: string; readonly source: ReturnType<typeof store.getState> } | null>(null);
  const overlay = useUiPresenceOverlay();
  const leftover = useSyncExternalStore(subscribeLeftoverSelectionV1, leftoverSelectionOverlayV1, leftoverSelectionOverlayV1);
  const component = record.component as Extract<Component, { type: "table" }>;
  const windowId = useContext(GuestDocumentWindowContext);
  const selectedCells = useSyncExternalStore(subscribeInteractionSelectionV1, () => component.interactionDomain ? interactionDomainSelectionV1(component.interactionDomain) : null, () => null);
  const revealedCell = useRef<string | null>(null);
  const pickBinding = (record.bindings ?? []).find((binding) => binding.trigger === "activate");
  const pickGranularity = component.granularity ?? undefined;
  const pendingPickRef = useRef<{ readonly row: number; readonly column: number; readonly extend: boolean; readonly origin: TablePickCellV1; readonly window: string | null; readonly table: string; readonly domain: string; readonly granularity: string; readonly action: NonNullable<typeof pickBinding>["action"] } | null>(null);
  const pickable = Boolean(component.interactionDomain && pickGranularity && pickBinding);
  const rows = useMemo(() => {
    void revision;
    const state = store.getState();
    return (record.children ?? []).map((id) => state.nodes.get(id)).filter((row): row is UiNodeRecord => !!row && row.component.type === "tableRow");
  }, [store, record, revision]);
  const window = component.window ?? undefined;
  const frozen = component as typeof component & { readonly frozenRows?: number | null; readonly frozenColumns?: number | null };
  const fixedRows = Math.min(rows.length, Math.max(0, Math.floor(frozen.frozenRows ?? 0)));
  const fixedColumns = Math.min(component.columns.length, Math.max(0, Math.floor(frozen.frozenColumns ?? 0)));
  const total = window ? Math.max(rows.length, Math.floor(window.total)) : rows.length;
  const rowOffset = window ? Math.max(fixedRows, Math.floor(window.offset)) : fixedRows;
  const leading = Math.max(0, rowOffset - fixedRows);
  const trailing = Math.max(0, total - rowOffset - (rows.length - fixedRows));
  const logicalRow = (position: number) => position < fixedRows ? position : rowOffset + position - fixedRows;
  const columnWindow = component.columnWindow ?? undefined;
  const columnTotal = columnWindow ? Math.max(component.columns.length, Math.floor(columnWindow.total)) : component.columns.length;
  const columnOffset = columnWindow ? Math.max(fixedColumns, Math.floor(columnWindow.offset)) : fixedColumns;
  const columnLeading = Math.max(0, columnOffset - fixedColumns);
  const columnTrailing = Math.max(0, columnTotal - columnOffset - (component.columns.length - fixedColumns));
  const logicalColumnAt = (position: number) => position < fixedColumns ? position : columnOffset + position - fixedColumns;
  const rowPx = treeRowHeightPx;
  const actionColumns = rows.reduce((widest, row) => Math.max(widest, ((row.component as Extract<Component, { type: "tableRow" }>).rowActions ?? []).length), 0);
  const hasActions = actionColumns > 0;
  const template = tableWindowColumnTemplate(component.columns.length, actionColumns, columnLeading, columnTrailing, fixedColumns);
  const [active, setActive] = useState(0);
  const activeRow = rows.some((_, position) => logicalRow(position) === active) ? active : logicalRow(0);
  const range = useLabel("ui.host.tableRowRange", { from: rows.length > fixedRows ? rowOffset + 1 : fixedRows > 0 ? 1 : 0, to: rows.length > fixedRows ? rowOffset + rows.length - fixedRows : fixedRows, total });
  const [servableRows, setServableRows] = useState<number | null>(null);
  const viewportCapRows = tableWindowViewportCapRowsV1(null, servableRows, total);
  const rowRange = component.rowLabel ? `${component.rowLabel}: ${rows.length > fixedRows ? rowOffset + 1 : fixedRows > 0 ? 1 : 0}–${rows.length > fixedRows ? rowOffset + rows.length - fixedRows : fixedRows} / ${total}` : range;
  const columnRange = `${component.columnLabel ? `${component.columnLabel}: ` : ""}${component.columns.length > fixedColumns ? columnOffset + 1 : fixedColumns > 0 ? 1 : 0}–${component.columns.length > fixedColumns ? columnOffset + component.columns.length - fixedColumns : fixedColumns} / ${columnTotal}`;
  const cellAt = (row: number, column: number): TablePickCellV1 | undefined => {
    if (!pickable || (row >= fixedRows && row < rowOffset) || (column >= fixedColumns && column < columnOffset)) return;
    const rowIndex = row < fixedRows ? row : row - rowOffset + fixedRows;
    const columnIndex = column < fixedColumns ? column : column - columnOffset + fixedColumns;
    const record = rows[rowIndex]?.component;
    const id = record?.type === "tableRow" ? record.cellIds?.[columnIndex] : undefined;
    if (id !== undefined) return { row, column, id };
  };
  const pendingOriginChanged = (pending: NonNullable<typeof pendingPickRef.current>): boolean => {
    if (!pickable || !pickBinding || pending.window !== windowId || pending.table !== record.key || pending.domain !== component.interactionDomain || pending.granularity !== pickGranularity || pending.action.scope !== pickBinding.action.scope || pending.action.name !== pickBinding.action.name || pending.action.version !== pickBinding.action.version) return true;
    const rowIndex = rows.findIndex((_, position) => logicalRow(position) === pending.origin.row);
    const columnIndex = component.columns.findIndex((_, position) => logicalColumnAt(position) === pending.origin.column);
    if (rowIndex < 0 || columnIndex < 0) return false;
    const origin = rows[rowIndex]?.component;
    return origin?.type !== "tableRow" || origin.cellIds?.[columnIndex] !== pending.origin.id;
  };
  useTreeWindowObserver(rootRef, windows, revision, store, (memory) => {
    const learned = memory.get(treeWindowPathOf(context.windowPath, record.key) ?? record.key)?.capacity ?? null;
    if (learned !== null) setServableRows((current) => (current === learned ? current : learned));
  });
  useEffect(() => {
    const wanted = focusRowRef.current;
    if (wanted === null || !rows.some((_, position) => logicalRow(position) === wanted)) return;
    const element = rootRef.current?.querySelector<HTMLElement>(`[data-table-row-index="${wanted}"]`);
    if (!element) return;
    focusRowRef.current = null;
    element.focus({ preventScroll: true });
  }, [rowOffset, fixedRows, rows]);
  useEffect(() => {
    const wanted = focusCellRef.current;
    if (!wanted || !component.columns.some((_, position) => logicalColumnAt(position) === wanted.column)) return;
    const pending = pendingPickRef.current;
    if (pending && pending.row === wanted.row && pending.column === wanted.column && pendingOriginChanged(pending)) {
      pendingPickRef.current = null;
      focusCellRef.current = null;
      anchorRef.current = null;
      return;
    }
    const row = rootRef.current?.querySelector<HTMLElement>(`[data-table-row-index="${wanted.row}"]`);
    const cell = row?.querySelector<HTMLElement>(`[data-table-column-index="${wanted.column}"]`);
    const target = cell?.querySelector<HTMLElement>("input, textarea, select, button, [contenteditable='true'], [tabindex]") ?? cell;
    if (!target) return;
    focusCellRef.current = null;
    target.focus({ preventScroll: true });
  }, [columnOffset, fixedColumns, component.columns.length, rows]);
  const addressedScopes = useMemo(() => new Set((selectedCells ?? []).flatMap((id) => {
    const pick = tableCellPickV1(id);
    return pick?.window === windowId && pick.table === record.key ? [pick.scope] : [];
  })), [selectedCells, windowId, record.key]);
  const currentAnchor = (): TablePickCellV1 | null => {
    const anchor = anchorRef.current;
    if (!anchor) return null;
    const mounted = cellAt(anchor.row, anchor.column);
    if (mounted && mounted.id !== anchor.id) { anchorRef.current = null; return null; }
    return anchor;
  };
  const dispatchPick = (merge: string, targets: readonly { readonly granularity: string; readonly id: string }[]) => {
    if (!pickBinding || targets.length === 0) return;
    void context.onIntent(context.store.buildIntent(record, pickBinding, treePickIntentInputV1(merge as Parameters<typeof treePickIntentInputV1>[0], targets)));
  };
  const rectangle = (anchor: TablePickCellV1, focus: TablePickCellV1) => {
    const cells = rows.flatMap((record, row) => {
      const logical = logicalRow(row);
      if (logical < Math.min(anchor.row, focus.row) || logical > Math.max(anchor.row, focus.row) || record.component.type !== "tableRow") return [];
      return (record.component.cellIds ?? []).map((id, column) => ({ row: logical, column: logicalColumnAt(column), id }));
    });
    return tablePickRectangleV1(anchor, focus, cells, pickGranularity!);
  };
  const pickAt = (cell: TablePickCellV1, modifiers: { readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean; readonly altKey?: boolean }): string => {
    pendingPickRef.current = null;
    const merge = interactionMergeFromModifiers(modifiers);
    const anchor = currentAnchor();
    if (merge === "range" && anchor) {
      dispatchPick("replace", rectangle(anchor, cell));
      return merge;
    }
    anchorRef.current = cell;
    dispatchPick(merge === "range" ? "replace" : merge, [{ granularity: pickGranularity!, id: cell.id }]);
    return merge;
  };
  const publishKeyboardPick = (cell: TablePickCellV1, extend: boolean) => {
    const anchor = currentAnchor();
    if (extend && anchor) dispatchPick("replace", rectangle(anchor, cell));
    else {
      anchorRef.current = cell;
      dispatchPick("replace", [{ granularity: pickGranularity!, id: cell.id }]);
    }
  };
  useEffect(() => {
    const pending = pendingPickRef.current;
    if (!pending) return;
    if (pendingOriginChanged(pending)) {
      pendingPickRef.current = null;
      focusCellRef.current = null;
      anchorRef.current = null;
      return;
    }
    const cell = cellAt(pending.row, pending.column);
    if (!cell) return;
    pendingPickRef.current = null;
    publishKeyboardPick(cell, pending.extend);
  }, [pickable, rows, rowOffset, fixedRows, columnOffset, fixedColumns]);
  useEffect(() => {
    const view = rootRef.current?.ownerDocument;
    if (!view) return;
    const end = () => {
      if (dragRef.current && dragRef.current.source !== store.getState()) anchorRef.current = null;
      dragRef.current = null;
    };
    view.addEventListener("mouseup", end);
    return () => view.removeEventListener("mouseup", end);
  }, [store]);
  useEffect(() => {
    const id = selectedCells?.find((id) => {
      const pick = tableCellPickV1(id);
      return pick !== null && pick.window === windowId && pick.table === record.key;
    });
    if (!id) { revealedCell.current = null; return; }
    const pick = tableCellPickV1(id);
    const scroller = scrollRef.current;
    if (!pick || !scroller || pick.row >= total || pick.column >= columnTotal) return;
    const mounted = cellAt(pick.row, pick.column);
    if (mounted && mounted.id !== pick.scope) return;
    if (id === revealedCell.current) return;
    revealedCell.current = id;
    if (pick.column >= fixedColumns) scroller.scrollLeft = tableWindowScrollLeftForColumnV1(pick.column, TABLE_COLUMN_WINDOW_WIDTH_PX, scroller.scrollLeft, scroller.clientWidth, fixedColumns);
    if (pick.row >= fixedRows) scroller.scrollTop = tableWindowScrollTopForRowV1(pick.row, rowPx, scroller.scrollTop, scroller.clientHeight - rowPx, fixedRows);
  }, [selectedCells, windowId, record.key, total, columnTotal, rowPx, fixedRows, fixedColumns, rows, rowOffset, columnOffset, pickable]);
  const moveTo = (index: number) => {
    setActive(index);
    focusRowRef.current = index;
    const scroller = scrollRef.current;
    if (scroller && index >= fixedRows) scroller.scrollTop = tableWindowScrollTopForRowV1(index, rowPx, scroller.scrollTop, scroller.clientHeight - rowPx, fixedRows);
    const element = rootRef.current?.querySelector<HTMLElement>(`[data-table-row-index="${index}"]`);
    if (element) {
      focusRowRef.current = null;
      element.focus({ preventScroll: true });
    }
  };
  const activateRow = (row: UiNodeRecord) => {
    if (rowActivationBinding(row)) {
      void dispatchTrigger(context, row, "activate");
    }
  };
  const moveCell = (row: number, column: number) => {
    focusCellRef.current = { row, column };
    const scroller = scrollRef.current;
    if (scroller) {
      if (column >= fixedColumns) scroller.scrollLeft = tableWindowScrollLeftForColumnV1(column, TABLE_COLUMN_WINDOW_WIDTH_PX, scroller.scrollLeft, scroller.clientWidth, fixedColumns);
      if (row >= fixedRows) scroller.scrollTop = tableWindowScrollTopForRowV1(row, rowPx, scroller.scrollTop, scroller.clientHeight - rowPx, fixedRows);
    }
    const cell = rootRef.current?.querySelector<HTMLElement>(`[data-table-row-index="${row}"] [data-table-column-index="${column}"]`);
    const target = cell?.querySelector<HTMLElement>("input, textarea, select, button, [contenteditable='true'], [tabindex]") ?? cell;
    if (target) {
      focusCellRef.current = null;
      target.focus({ preventScroll: true });
    }
  };
  const onRowKeyDown = (event: import("../../⚛️react-port/🟦️.ts").KeyboardEvent<HTMLDivElement>, row: UiNodeRecord, index: number) => {
    if (event.defaultPrevented || event.nativeEvent.isComposing) return;
    if (event.target !== event.currentTarget) {
      const cell = (event.target as HTMLElement).closest<HTMLElement>("[data-table-column-index]");
      if (pickable && cell && !event.altKey) {
        const target = event.target as HTMLElement;
        const modified = event.ctrlKey || event.metaKey;
        if (modified && target.matches('[data-draft-dirty="true"], textarea, select, [contenteditable="true"]')) return;
        const horizontal = event.key === "ArrowLeft" || event.key === "ArrowRight";
        if (!modified && horizontal && (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) {
          const edge = event.key === "ArrowLeft" ? 0 : target.value.length;
          if (target.selectionStart !== edge || target.selectionEnd !== edge) return;
        }
        const current = { row: index, column: Number(cell.getAttribute("data-table-column-index")) };
        const keyboardEnd = component.keyboardEnd;
        const validEnd = keyboardEnd && Number.isInteger(keyboardEnd.row) && keyboardEnd.row >= 0 && keyboardEnd.row < total
          && Number.isInteger(keyboardEnd.column) && keyboardEnd.column >= 0 && keyboardEnd.column < columnTotal;
        const next = modified && event.key === "Home"
          ? { row: 0, column: 0 }
          : modified && event.key === "End"
            ? (validEnd ? keyboardEnd : { row: total - 1, column: columnTotal - 1 })
            : tableWindowStepCellV1(event.key, current, total, columnTotal);
        if (next) {
          event.preventDefault();
          const origin = cellAt(current.row, current.column);
          if (event.shiftKey && !anchorRef.current && origin) anchorRef.current = origin;
          const known = cellAt(next.row, next.column);
          if (!known && (!origin || !pickBinding || !component.interactionDomain || !pickGranularity)) return;
          pendingPickRef.current = known || !origin || !pickBinding || !component.interactionDomain || !pickGranularity ? null : { ...next, extend: event.shiftKey, origin, window: windowId, table: record.key, domain: component.interactionDomain, granularity: pickGranularity, action: { ...pickBinding.action } };
          moveCell(next.row, next.column);
          if (known) publishKeyboardPick(known, event.shiftKey);
          return;
        }
      }
      if (cell && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
        const nextRow = tableWindowNextRowV1(event.key, index, total, 1);
        if (nextRow !== null && nextRow !== index) {
          event.preventDefault();
          moveCell(nextRow, Number(cell.getAttribute("data-table-column-index")));
        }
        return;
      }
      if (!pickable && cell && !event.altKey && (event.ctrlKey || event.metaKey)) {
        const current = Number(cell.getAttribute("data-table-column-index"));
        const next = tableWindowNextColumnV1(event.key, current, columnTotal);
        if (next !== null) {
          event.preventDefault();
          moveCell(index, next);
          return;
        }
      }
      const buttons = Array.from(event.currentTarget.querySelectorAll<HTMLElement>("[data-table-row-action]"));
      const position = buttons.indexOf(event.target as HTMLElement);
      if (event.key === "ArrowRight" && position >= 0 && position < buttons.length - 1) buttons[position + 1]!.focus();
      else if (event.key === "ArrowLeft" && position > 0) buttons[position - 1]!.focus();
      else if (event.key === "Escape" || (event.key === "ArrowLeft" && position === 0)) event.currentTarget.focus();
      else return;
      event.preventDefault();
      return;
    }
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      activateRow(row);
      return;
    }
    if (event.key === "ArrowRight") {
      const first = event.currentTarget.querySelector<HTMLElement>("[data-table-column-index] input, [data-table-column-index] textarea, [data-table-column-index] select, [data-table-column-index] button, [data-table-column-index] [contenteditable='true'], [data-table-column-index][tabindex]") ?? event.currentTarget.querySelector<HTMLElement>("[data-table-row-action]");
      if (first) {
        event.preventDefault();
        first.focus();
      }
      return;
    }
    const page = Math.max(1, Math.floor(((scrollRef.current?.clientHeight ?? 2 * rowPx) - rowPx) / rowPx));
    const next = tableWindowNextRowV1(event.key, index, total, page);
    if (next === null) return;
    event.preventDefault();
    moveTo(next);
  };
  const cellClass = "flex min-w-0 items-center truncate px-single";
  return (
    <div
      ref={rootRef}
      id={nodeDomId(store, record, context.domScope)}
      data-ui-node-id={record.id}
      data-ui-node-key={record.key}
      role="grid"
      aria-label={component.label}
      aria-rowcount={total + 1}
      aria-colcount={columnTotal + (hasActions ? 1 : 0)}
      aria-multiselectable={pickable || undefined}
      aria-busy={record.activity === "loading" || record.activity === "waiting" || undefined}
      className={cn("flex min-h-0 min-w-0 flex-1 flex-col", activityBorderClass(record))}
      style={layoutSpecStyle(record.layout)}
    >
      <div ref={scrollRef} role="rowgroup" data-slot="table-window-scroll" data-table-viewport-cap={viewportCapRows ?? undefined} className="min-h-0 min-w-0 flex-1 overflow-auto" style={{ scrollPaddingTop: rowPx, maxHeight: viewportCapRows === null ? undefined : (viewportCapRows + 1) * rowPx }}>
        <div
          {...(treeWindowDomAttributes(columnWindow, component.columns.length - fixedColumns, `${record.key}.columns`, treeWindowPathOf(context.windowPath, `${record.key}.columns`)) ?? {})}
          data-tree-window-axis={columnWindow ? "column" : undefined}
          className="min-w-0"
          style={{ width: columnWindow ? columnTotal * TABLE_COLUMN_WINDOW_WIDTH_PX : undefined }}
        >
          <div role="row" aria-rowindex={1} data-shared-border-frame="" data-shared-border-edges="bottom" className="sticky top-0 z-10 grid min-w-0 ui-surface text-2xs font-semibold uppercase tracking-wide text-muted-foreground" style={{ gridTemplateColumns: template, height: rowPx }}>
            {component.columns.map((column, position) => {
              const logicalColumn = logicalColumnAt(position);
              return (
                <Fragment key={logicalColumn}>
                  {columnLeading > 0 && position === fixedColumns ? <div aria-hidden="true" data-table-column-spacer="leading" /> : null}
                  <div role="columnheader" aria-colindex={logicalColumn + 1} data-tree-window-column={logicalColumn} data-table-column-index={logicalColumn} className={cn(cellClass, position < fixedColumns && "ui-surface")} style={position < fixedColumns ? { position: "sticky", left: position * TABLE_COLUMN_WINDOW_WIDTH_PX, zIndex: 2 } : undefined}>
                    {column}
                  </div>
                </Fragment>
              );
            })}
            {columnLeading > 0 && fixedColumns >= component.columns.length ? <div aria-hidden="true" data-table-column-spacer="leading" /> : null}
            {hasActions ? (
              <div role="columnheader" aria-colindex={columnTotal + 1} className={cellClass}>
                {component.actionsLabel ?? ""}
              </div>
            ) : null}
            {columnTrailing > 0 ? <div aria-hidden="true" data-table-column-spacer="trailing" /> : null}
          </div>
          <div {...(treeWindowDomAttributes(window, rows.length - fixedRows, record.key, treeWindowPathOf(context.windowPath, record.key)) ?? {})} className="min-w-0">
            {rows.map((row, position) => {
              const index = logicalRow(position);
              const props = row.component as Extract<Component, { type: "tableRow" }>;
              const cellNodes = row.children ?? [];
              const cellIds = pickable ? (props.cellIds ?? []) : [];
              const name = props.cells[0] ?? row.key;
              const rowDomId = nodeDomId(store, row, context.domScope);
              const cellContext: UiInterpreterContext = { ...context, domScope: rowDomId };
              return (
                <Fragment key={row.key}>
                {leading > 0 && position === fixedRows ? <div aria-hidden="true" data-tree-window-spacer="leading" style={{ height: leading * rowPx }} /> : null}
                <div
                  id={rowDomId}
                  data-ui-node-id={row.id}
                  data-ui-node-key={row.key}
                  data-tree-window-row={index}
                  data-table-row-index={index}
                  role="row"
                  aria-rowindex={index + 2}
                  tabIndex={index === activeRow ? 0 : -1}
                  onFocus={(event) => {
                    if (event.target === event.currentTarget) setActive(index);
                  }}
                  onClick={(event) => {
                    if (event.target === event.currentTarget) {
                      moveTo(index);
                      return;
                    }
                    if ((event.target as HTMLElement).closest("input, textarea, select, button, [contenteditable='true'], [role='button'], [role='textbox']")) return;
                    const picked = (event.target as HTMLElement).closest<HTMLElement>("[data-table-cell-id]");
                    if (picked) {
                      picked.focus({ preventScroll: true });
                      return;
                    }
                    moveTo(index);
                  }}
                  onDoubleClick={(event) => {
                    if (!(event.target as HTMLElement).closest("input, textarea, select, button, [contenteditable='true'], [role='button'], [role='textbox']")) activateRow(row);
                  }}
                  onKeyDown={(event) => onRowKeyDown(event, row, index)}
                  data-shared-border-frame="" data-shared-border-edges="bottom"
                  className={cn("grid min-w-0 cursor-default text-xs outline-none hover:bg-muted/40 focus-visible:bg-muted/60", position < fixedRows && "ui-surface")}
                  style={{ gridTemplateColumns: template, minHeight: rowPx, height: cellNodes.length > 0 ? undefined : rowPx, ...(position < fixedRows ? { position: "sticky", top: (position + 1) * rowPx, zIndex: 5 } : {}) }}
                >
                  {component.columns.map((column, cell) => {
                    const logicalColumn = logicalColumnAt(cell);
                    const cellId = cellIds[cell];
                    const picked = cellId !== undefined && (overlay.byKey.get(cellId)?.selected === true || leftoverItemSelectedV1(cellId, leftover?.ids) || addressedScopes.has(cellId));
                    const pickCell: TablePickCellV1 | undefined = cellId === undefined ? undefined : { row: index, column: logicalColumn, id: cellId };
                    return (
                      <Fragment key={logicalColumn}>
                      {columnLeading > 0 && cell === fixedColumns ? <div aria-hidden="true" data-table-column-spacer="leading" /> : null}
                      <div
                        role="gridcell"
                        aria-colindex={logicalColumn + 1}
                        aria-selected={pickCell ? picked : undefined}
                        data-table-column-index={logicalColumn}
                        data-table-cell-id={cellId}
                        data-selected={picked || undefined}
                        tabIndex={pickCell && !cellNodes[cell] ? -1 : undefined}
                        onMouseDown={pickCell ? (event) => {
                          if (event.button !== 0) return;
                          const source = store.getState();
                          if (source.revision !== revision) return;
                          if (dragRef.current && dragRef.current.source !== source) { dragRef.current = null; anchorRef.current = null; }
                          const merge = pickAt(pickCell, event);
                          const field = event.currentTarget.querySelector<HTMLElement>("input, textarea, [contenteditable='true']");
                          if (!field || event.currentTarget.ownerDocument.activeElement !== field) {
                            event.preventDefault();
                            (field ?? event.currentTarget).focus({ preventScroll: true });
                          }
                          dragRef.current = merge === "replace" || merge === "range" ? { last: pickCell.id, source } : null;
                        } : undefined}
                        onMouseEnter={pickCell ? (event) => {
                          const drag = dragRef.current;
                          if (drag && (drag.source !== store.getState() || drag.source.revision !== revision)) {
                            dragRef.current = null;
                            anchorRef.current = null;
                            return;
                          }
                          if (!drag || (event.buttons & 1) === 0 || drag.last === pickCell.id || !anchorRef.current) return;
                          drag.last = pickCell.id;
                          dispatchPick("replace", rectangle(anchorRef.current, pickCell));
                        } : undefined}
                        className={cn(cell < fixedColumns && "ui-surface", cellNodes[cell] !== undefined ? "flex min-w-0 items-center overflow-visible px-single" : cellClass, pickCell && "cursor-cell select-none outline-none focus-within:ring-2 focus-within:ring-inset focus-within:ring-ring focus:ring-2 focus:ring-inset focus:ring-ring", picked && "bg-primary/15 ring-1 ring-inset ring-primary")}
                        title={cellNodes[cell] ? undefined : (props.cells[cell] ?? "")}
                        style={cell < fixedColumns ? { position: "sticky", left: cell * TABLE_COLUMN_WINDOW_WIDTH_PX, zIndex: 1 } : undefined}
                      >
                        {cellNodes[cell] ? <UiNodeView store={store} id={cellNodes[cell]!} context={cellContext} /> : (props.cells[cell] ?? "")}
                      </div>
                      </Fragment>
                    );
                  })}
                  {columnLeading > 0 && fixedColumns >= component.columns.length ? <div aria-hidden="true" data-table-column-spacer="leading" /> : null}
                  {hasActions ? (
                    <div role="gridcell" aria-colindex={columnTotal + 1} className="flex min-w-0 items-center gap-single px-single">
                      {(props.rowActions ?? []).map((action, actionIndex) => (
                        <TableRowActionButton key={actionIndex} action={action} name={name} busy={props.target ? rowAdmission.isPending(props.target, action) : false} unavailable={!rowAdmission.active} refused={rowAdmission.refusedBy(action)} onRun={() => rowAdmission.dispatch(row.id, row.key, actionIndex, rowActionAdmissionKeyV1(props.target!, action))} />
                      ))}
                    </div>
                  ) : null}
                  {columnTrailing > 0 ? <div aria-hidden="true" data-table-column-spacer="trailing" /> : null}
                </div>
                </Fragment>
              );
            })}
            {leading > 0 && fixedRows >= rows.length ? <div aria-hidden="true" data-tree-window-spacer="leading" style={{ height: leading * rowPx }} /> : null}
            {trailing > 0 ? <div aria-hidden="true" data-tree-window-spacer="trailing" style={{ height: trailing * rowPx }} /> : null}
          </div>
        </div>
      </div>
      <div role="status" aria-live="polite" className="shrink-0 px-single text-2xs text-muted-foreground">
        {rowRange} · {columnRange}
      </div>
    </div>
  );
}
//#endregion 📊️TableWindow

/** 🌳️ Renders one record's component, recursing into children via {@link UiNodeView} — never reads a
 * child's own record directly, only its id, so a child's change never re-renders this switch. */
function renderComponent(store: UiDocumentStore, record: UiNodeRecord, context: UiInterpreterContext, controls?: UiControlContext): ReactNode {
  const busyShell = interpretUiNodeBusyShell(record);
  if (busyShell) return busyShell;
  switch (record.component.type) {
    case "container":
      return <ContainerView store={store} record={record} context={context} />;
    case "text":
      return <TextView record={record} />;
    case "button":
    case "input":
    case "select":
    case "toggle":
    case "slider":
    case "numberStepper":
    case "ring":
    case "iconSelect":
      return <OrdinaryControlView record={record} context={controls ?? documentControlContext(context)} />;
    case "separator":
      return <hr className={cn("border-0", borderNormalTopClass)} data-ui-node-id={record.id} data-ui-node-key={record.key} />;
    case "keyValueList":
      return <KeyValueListView record={record} />;
    case "progress":
      return <ProgressView record={record} />;
    case "tree":
      return <TreeView store={store} record={record} context={context} />;
    case "treeSection":
    case "treeItem":
      return <TreeView store={store} record={record} context={context} detached />;
    case "image":
      return <ImageView record={record} store={store} />;
    case "surface":
      return <SurfaceView record={record} context={context} />;
    case "extension":
      return <ExtensionView record={record} />;
    case "table":
      return <TableView key={record.key} store={store} record={record} context={context} />;
    default:
      return <UnknownComponentView record={record} />;
  }
}

/** 🌳️ The atomic per-node subscribing unit — reads exactly `id`'s own record via `useUiNode`, so it
 * re-renders when (and only when) THAT record changes. */
export function UiNodeView({ store, id, context }: { readonly store: UiDocumentStore; readonly id: UiNodeId; readonly context: UiInterpreterContext }): ReactElement | null {
  const record = useUiNode(store, id);
  if (!record) return null;
  return <>{renderComponent(store, record, context)}</>;
}
//#endregion 🔖️UiInterpreter
