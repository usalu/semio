// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🔺️DiffViewHost/component.tsx
/** 🆚️ `🔺️DiffViewHost` — the bounded text-diff scene host for unified and split views. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { hostContinuations } from "@semio-tech/framework-async/continuation";
import { LINE_DIFF_LIMITS, driveLineDiff, lineDiffWork, type LineDiffKind as DiffLineKind, type LineDiffRow as DiffLine, type LineDiffUpdate } from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🆚️line-diff/🟦️.ts";
import { useCallback, useContext, useEffect, useMemo, useRef, useState, type MouseEvent, type ReactElement } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps, type Conflict } from "@semio-tech/framework";
import { Button, cn, ContextMenuController, useLabel, type ContextMenuItem } from "@semio-tech/ui-react";
import { openSurfaceContextMenu, useShellContextMenuFallback, type SurfaceContextMenuResult, useMapContextMenuSpecs } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️DiffViewHost
//#region DiffViewHost
//#region Types
type SplitRow = { readonly left?: DiffLine; readonly right?: DiffLine };
//#endregion Types

/** 🪞️ Pairs consecutive remove/add runs into aligned rows for the split-pane layout; equal lines mirror onto both sides. */
function buildSplitRows(diff: readonly DiffLine[]): SplitRow[] {
  const rows: SplitRow[] = [];
  let i = 0;
  while (i < diff.length) {
    const line=diff[i];if(!line)throw Error("Complete split diff line required");
    if (line.kind === "equal") {
      rows.push({ left: line, right: line });
      i += 1;
      continue;
    }
    const removes: DiffLine[] = [];
    while(i<diff.length){const removed=diff[i];if(!removed)throw Error("Complete removed split diff line required");if(removed.kind!=="remove")break;removes.push(removed);i++;}
    const adds: DiffLine[] = [];
    while(i<diff.length){const added=diff[i];if(!added)throw Error("Complete added split diff line required");if(added.kind!=="add")break;adds.push(added);i++;}
    const pairCount = Math.max(removes.length, adds.length);
    for (let pair = 0; pair < pairCount; pair += 1) {
      rows.push({ left: removes[pair], right: adds[pair] });
    }
  }
  return rows;
}
//#endregion LineDiff

//#region Rendering
const DIFF_LINE_CLASS: Record<DiffLineKind, string> = {
  equal: "text-foreground",
  add: "text-diff-added",
  remove: "text-destructive",
};

const DIFF_LINE_PREFIX: Record<DiffLineKind, string> = { equal: " ", add: "+", remove: "-" };

function UnifiedDiff({ lines }: { readonly lines: readonly DiffLine[] }) {
  return (
    <div className="semio-diff-view-unified font-mono text-xs">
      {lines.map((line, index) => (
        <div key={index} className={cn("flex gap-single whitespace-pre-wrap px-single", DIFF_LINE_CLASS[line.kind])}>
          <span className="text-muted-foreground w-10 shrink-0 select-none text-right tabular-nums">{line.beforeNo ?? ""}</span>
          <span className="text-muted-foreground w-10 shrink-0 select-none text-right tabular-nums">{line.afterNo ?? ""}</span>
          <span className="w-3 shrink-0 select-none">{DIFF_LINE_PREFIX[line.kind]}</span>
          <span className="min-w-0 flex-1">{line.text}</span>
        </div>
      ))}
    </div>
  );
}

function SplitDiffLine({ line, side }: { readonly line?: DiffLine; readonly side: "left" | "right" }) {
  return (
    <div className={cn("semio-diff-view-split-pane flex min-w-0 gap-single whitespace-pre-wrap px-single font-mono text-xs", line ? DIFF_LINE_CLASS[line.kind] : "text-muted-foreground")}>
      <span className="text-muted-foreground w-10 shrink-0 select-none text-right tabular-nums">{line ? (side === "left" ? line.beforeNo : line.afterNo) : ""}</span>
      <span className="min-w-0 flex-1">{line?.text ?? ""}</span>
    </div>
  );
}

function SplitDiff({ rows }: { readonly rows: readonly SplitRow[] }) {
  return (
    <div className="semio-diff-view-split min-h-0 w-full">
      {rows.map((row, index) => (
        <div key={index} className="semio-diff-view-split-row grid grid-cols-[minmax(0,1fr)_1px_minmax(0,1fr)] gap-x-single">
          <SplitDiffLine line={row.left} side="left" />
          <div className="bg-border" />
          <SplitDiffLine line={row.right} side="right" />
        </div>
      ))}
    </div>
  );
}
//#endregion Rendering

type VisibleDiff = LineDiffUpdate | { readonly kind: "cancelled" };

function useDiffView(before: string, after: string) {
  const [attempt, setAttempt] = useState(0);
  const request = useMemo(() => ({ before, after, attempt }), [before, after, attempt]);
  const immediate = useMemo(() => {
    if (before.length + after.length > LINE_DIFF_LIMITS.synchronousCodeUnits) return null;
    if (before.split("\n").length * after.split("\n").length > LINE_DIFF_LIMITS.synchronousCells) return null;
    const step = lineDiffWork(before, after).next();
    return step.done ? step.value : null;
  }, [before, after]);
  const [publication, setPublication] = useState<{ readonly request: typeof request; readonly update: VisibleDiff } | null>(null);
  const cancelledRef = useRef<typeof request | null>(null);
  const cancelRef = useRef<{ readonly request: typeof request; readonly cancel: () => void } | null>(null);

  useEffect(() => {
    if (immediate || cancelledRef.current === request) return;
    const cancel = driveLineDiff(lineDiffWork(request.before, request.after), run => hostContinuations.schedule(run, 0), update => {
      setPublication({ request, update });
    });
    cancelRef.current = { request, cancel };
    return () => {
      cancel();
      if (cancelRef.current?.request === request && cancelRef.current.cancel === cancel) cancelRef.current = null;
    };
  }, [request, immediate]);

  const update: VisibleDiff = immediate ?? (publication?.request === request ? publication.update : { kind: "pending", compared: 0, total: LINE_DIFF_LIMITS.maxWork });
  const cancel = (): void => {
    cancelledRef.current = request;
    if (cancelRef.current?.request === request) cancelRef.current.cancel();
    setPublication({ request, update: { kind: "cancelled" } });
  };
  return { update, cancel, retry: () => setAttempt(value => value + 1) };
}

function DiffBody({ before, after, split = false }: { readonly before: string; readonly after: string; readonly split?: boolean }): ReactElement {
  const { update, cancel, retry } = useDiffView(before, after);
  const comparingLabel = useLabel("ui.host.diffProgress");
  const cancelLabel = useLabel("ui.common.cancel");
  const cancelledLabel = useLabel("ui.host.diffCancelled");
  const retryLabel = useLabel("ui.host.diffRetry");
  const exhaustedLabel = useLabel("ui.host.diffBudgetExhausted");
  const invalidTextLabel = useLabel("ui.host.diffInvalidText");
  const rows = useMemo(() => update.kind === "complete" && split ? buildSplitRows(update.lines) : [], [update, split]);
  if (update.kind === "complete") return split ? <SplitDiff rows={rows} /> : <UnifiedDiff lines={update.lines} />;
  if (update.kind === "pending") {
    return <div className="flex flex-wrap items-center gap-single">
      <div role="status">{comparingLabel}</div>
      <progress aria-label={comparingLabel} value={update.compared || undefined} max={update.total} />
      <Button type="button" variant="outline" icon="x" onClick={cancel}>{cancelLabel}</Button>
    </div>;
  }
  if (update.kind === "cancelled") {
    return <div className="flex flex-wrap items-center gap-single">
      <div role="status">{cancelledLabel}</div>
      <Button type="button" variant="outline" icon="rotate-ccw" onClick={retry}>{retryLabel}</Button>
    </div>;
  }
  return <div role="status">{update.kind === "budget-exhausted" ? exhaustedLabel : invalidTextLabel}</div>;
}

//#region 🔖️ConflictDiff
/** ⚔️ Builds this host's `before`/`after` pair for a selected open {@link Conflict} (contract freeze
 * §C5/§C9) — `before` is the caller-supplied current-document text (empty when no synchronous
 * snapshot is in hand yet), `after` is the incoming `Quarantined` envelopes pretty-printed, or a
 * placeholder naming the touched edits for a `Degraded` conflict (there is no separate "incoming"
 * payload to diff against once a degraded batch already applied). */
export function conflictDiffText(conflict: Conflict, current: string): { readonly before: string; readonly after: string } {
  if (conflict.kind.kind === "quarantined") return { before: current, after: JSON.stringify(conflict.kind.envelopes, null, 2) };
  return { before: current, after: `// degraded edits: ${conflict.kind.edit_ids.join(", ")}` };
}

/** ⚔️ Renders a `before`/`after` conflict pair through this host's own unified diff renderer —
 * `📌️ChromePanels`' Conflicts panel reuses it directly for "incoming vs current" without needing a
 * full `DiffViewScene` component-scene node (see {@link conflictDiffText}). */
export function ConflictDiffPreview({ before, after }: { readonly before: string; readonly after: string }): ReactElement {
  return <DiffBody before={before} after={after} />;
}
//#endregion 🔖️ConflictDiff

//#region Component
/** 🆚️ Renders a `DiffViewScene`: a minimal, dependency-free line-based diff between `before`/`after`, unified (default) or split per `mode`. */
export function DiffViewHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.diffView;
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.diff");
  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>) => {
      onAction({ controllerId: node.controllerId, action, args: { surfaceId: node.surfaceId, ...args } });
    },
    [node.controllerId, node.surfaceId, onAction],
  );
  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const before = scene?.before ?? "";
  const after = scene?.after ?? "";

  //#region ContextMenu
  /** 🖱️ `DiffViewScene` carries only `before`/`after`/`mode` — no per-line pick/selection state reaches this
   * host — so `hits`/`selection` stay empty per surface convention (see `🌳️GraphTimelineHost`). */
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      if (!requestContextMenu) return;
      event.preventDefault();
      event.stopPropagation();
      void (async () => {
        const menu = await openSurfaceContextMenu(
          requestContextMenu,
          {
            menu: { id: "diffView", args: null },
            surface: { surfaceId: node.surfaceId, kind: "diffView", hits: [], selection: [] },
            windowInstanceId: windowInstanceId ?? undefined,
            point: { x: event.clientX, y: event.clientY },
          },
          mapContextMenu,
          shellContextMenuFallback,
        );
        setContextMenu({ x: event.clientX, y: event.clientY, ...menu });
      })();
    },
    [mapContextMenu, node.surfaceId, requestContextMenu, shellContextMenuFallback, windowInstanceId],
  );
  //#endregion ContextMenu

  if (!scene) return <div className="semio-diff-view-empty">{emptySceneLabel}</div>;

  return (
    <div
      className="semio-diff-view-host h-full min-h-0 w-full overflow-auto p-single"
      data-surface-id={node.surfaceId}
      data-diff-language={scene.language}
      onContextMenu={onContextMenu}
    >
      <DiffBody before={before} after={after} split={scene.mode === "split"} />
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={contextMenu != null}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
    </div>
  );
}
//#endregion Component
//#endregion DiffViewHost
//#endregion 🔖️DiffViewHost
