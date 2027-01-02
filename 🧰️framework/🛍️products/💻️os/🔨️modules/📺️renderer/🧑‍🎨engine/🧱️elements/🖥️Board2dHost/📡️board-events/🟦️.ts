/** 📡️ Board2dHost events: the transient and flush-now event names, the gesture id and row camera, the event coalescing and the live mirror mutations collected from the board events. */
import type { BoardCamera, BoardEventRow } from "../🔬️board-parsing/🟦️.ts";

//#region 🔖️Board2dHost
//#region BoardEvents
// 🐁️ `hover` is the highest-frequency row the engine emits and it is NOT an `applyBoardEvents` payload:
// it travels on the framework's own `interactionHover` lane through {@link latestBoard2dHoverId}, so a
// pointermove never queues a retained board-events job. `nodeMove` and `transformPreview` are live-preview
// frames for sibling panes only: a finished gesture is ONE `gesture` record, never its frames.
const BOARD_TRANSIENT_EVENT_NAMES = new Set(["nodeMove", "transformPreview", "preselect", "brushPreview", "linkCompatibleNodes", "linkTargetRing", "hover"]);
const BOARD_FLUSH_NOW_EVENT_NAMES = new Set(["gesture", "select", "preselectCancel", "brushCandidates", "brushPlace", "edgeCreate", "edgeDelete", "nodeDelete", "regionCreate", "regionResize"]);

/** 🗃️ Buffers document rows and folds consecutive camera samples after peers have consumed each preview. */
export function bufferBoard2dEvents(buffer: BoardEventRow[], rows: readonly BoardEventRow[], includeCamera = true): boolean {
  let added = false;
  for (const row of rows) {
    if (BOARD_TRANSIENT_EVENT_NAMES.has(row.name)) continue;
    if (row.name === "camera") {
      if (!includeCamera || !board2dRowCamera(row)) continue;
      if (buffer.at(-1)?.name === "camera") {
        buffer[buffer.length - 1] = row;
        added = true;
        continue;
      }
    }
    buffer.push(row);
    added = true;
  }
  return added;
}

/** 🪪️ The `gestureId` a `select` or `gesture` row carries, `undefined` for an untagged row. */
function board2dGestureId(row: BoardEventRow): string | undefined {
  const id = (row.payload as { readonly gestureId?: unknown } | undefined)?.gestureId;
  return typeof id === "string" ? id : undefined;
}

/** 🎥️ The camera a `camera` row carries; `null` for a row that carries none. */
function board2dRowCamera(row: BoardEventRow): BoardCamera | null {
  const payload = row.payload as Partial<BoardCamera> | undefined;
  return typeof payload?.x === "number" && typeof payload.y === "number" && typeof payload.zoom === "number" ? { x: payload.x, y: payload.y, zoom: payload.zoom } : null;
}

/**
 * 📬️ Drops transient rows, takes the latest `camera` out of the batch, keeps every other row in order, and flags
 * whether the buffer should flush now: any terminal row does, except a `select` tagged with a `gestureId`
 * whose `gesture` record the batch does not carry — an open gesture's selection leaves with its record, never
 * mid-gesture. The camera is view state: it leaves on the view lane (`setCamera`) and never inside
 * `applyBoardEvents`, so a pan is never a command row. The shared corpus
 * `🧪️tests/🧫️fixtures/🧫️board-event-coalescing/🔣️.json` pins this and the wgpu twin `coalesce_owned_board_events`.
 */
export function coalesceBoard2dEventRows(rows: readonly BoardEventRow[]): { readonly flushNow: boolean; readonly rows: readonly BoardEventRow[]; readonly camera: BoardCamera | null } {
  const recorded = new Set(rows.filter((row) => row.name === "gesture").map(board2dGestureId));
  let flushNow = false;
  let camera: BoardCamera | null = null;
  const rest: BoardEventRow[] = [];
  for (const row of rows) {
    if (BOARD_TRANSIENT_EVENT_NAMES.has(row.name)) continue;
    if (row.name === "camera") {
      camera = board2dRowCamera(row) ?? camera;
      continue;
    }
    const gestureId = row.name === "select" ? board2dGestureId(row) : undefined;
    if (BOARD_FLUSH_NOW_EVENT_NAMES.has(row.name) && (gestureId === undefined || recorded.has(gestureId))) flushNow = true;
    rest.push(row);
  }
  return { flushNow, rows: rest, camera };
}

/** 📨️ Serializes the coalesced document batch for callers that need its wire representation. */
export function coalesceBoard2dEvents(rows: readonly BoardEventRow[]): { readonly flushNow: boolean; readonly eventsJson: string; readonly camera: BoardCamera | null } {
  const batch = coalesceBoard2dEventRows(rows);
  return { flushNow: batch.flushNow, eventsJson: JSON.stringify(batch.rows), camera: batch.camera };
}

/** 🧾️ A complete Board selection action, with the old page members that disappeared. */
export type BoardSelectionAction = { readonly mode: "replace"; readonly ids: string[] } | { readonly mode: "delta"; readonly ids: string[]; readonly removedIds: string[]; readonly anchorOrdinals: number[] };

/** 🧮️ Converts a complete native selection to the owning app's typed action. */
export function boardSelectionAction(value: unknown): BoardSelectionAction | null {
  if (!value || typeof value !== "object") return null;
  const payload = value as Record<string, unknown>;
  const validIds = (ids: unknown): ids is string[] => Array.isArray(ids) && ids.every((id) => typeof id === "string" && id.length > 0);
  if (!validIds(payload.ids)) return null;
  const ids = payload.ids;
  if (["additive", "subtractive", "invertive"].includes(payload.gestureMergeMode as string) && validIds(payload.anchorIds)) {
    const next = new Set(ids);
    const anchor = new Set(payload.anchorIds);
    const anchorOrdinals = ids.flatMap((id, index) => anchor.has(id) ? [index] : []);
    return { mode: "delta", ids, removedIds: payload.anchorIds.filter((id) => !next.has(id)), anchorOrdinals };
  }
  return { mode: "replace", ids };
}

const BOARD_INLINE_SELECTION_BYTES = 16 * 1024;

/** 📬️ Partitions oversized selection actions without reordering adjacent document rows. */
export function partitionBoardEventActions(rows: readonly BoardEventRow[], selectionAction?: string): { action: string; args: Record<string, unknown> }[] {
  const result: { action: string; args: Record<string, unknown> }[] = [];
  let pending: BoardEventRow[] = [];
  const flush = () => {
    if (pending.length) result.push({ action: "applyBoardEvents", args: { eventsJson: JSON.stringify(pending) } });
    pending = [];
  };
  for (const row of rows) {
    let selection: BoardSelectionAction | null = null;
    if (selectionAction && row.name === "select") {
      const json = JSON.stringify(row);
      if (json.length > BOARD_INLINE_SELECTION_BYTES || (json.length * 3 > BOARD_INLINE_SELECTION_BYTES && new TextEncoder().encode(json).length > BOARD_INLINE_SELECTION_BYTES)) {
        selection = boardSelectionAction(row.payload);
      }
    }
    if (selection && selectionAction) {
      flush();
      result.push({ action: selectionAction, args: selection });
    } else pending.push(row);
  }
  flush();
  return result;
}

/** 🚦️ Dispatches consecutive Board document batches only after the previous action settles. */
export function createBoardEventActionLane(send: (action: string, args: Record<string, unknown>) => PromiseLike<unknown>) {
  type PendingAction = { task: () => unknown; resolve: (accepted: boolean) => void; independent: boolean; next: PendingAction | null };
  let head: PendingAction | null = null;
  let tail: PendingAction | null = null;
  let active = false;
  function advance() {
    const entry = head;
    if (!entry) {
      active = false;
      return;
    }
    head = entry.next;
    entry.next = null;
    if (!head) tail = null;
    active = true;
    const finish = (accepted: boolean) => {
      entry.resolve(accepted);
      if (!accepted) {
        while (head && !head.independent) {
          const dependent = head;
          head = dependent.next;
          dependent.resolve(false);
        }
        if (!head) tail = null;
      }
      advance();
    };
    try {
      Promise.resolve(entry.task()).then(value => {
        const outcome = value && typeof value === "object" ? (value as { kind?: unknown }).kind : undefined;
        finish(outcome !== "refused" && outcome !== "superseded");
      }, () => finish(false));
    } catch { finish(false); }
  }
  const run = (task: () => unknown, independent = false): Promise<boolean> => new Promise(resolve => {
    const entry = { task, resolve, independent, next: null };
    if (tail) tail.next = entry;
    else head = entry;
    tail = entry;
    if (!active) advance();
  });
  const enqueue = (actions: readonly { action: string; args: Record<string, unknown> }[]) => {
    for (const action of actions) void run(() => send(action.action, action.args));
  };
  enqueue.run = run;
  return enqueue;
}

/** 🐢️ Live cross-pane mirror payload extracted from a batch of freshly-drained rows — positions/selection/preselect only, everything else (camera, brush/link chrome, hover) stays pane-local. */
export type BoardLiveMirrorMutations = {
  readonly positions: readonly { readonly id: string; readonly x: number; readonly y: number }[];
  readonly selectionIds: readonly string[] | null;
  readonly preselect: { readonly ids: readonly string[]; readonly removedIds: readonly string[] } | null;
  readonly clearPreselect: boolean;
};

function stringArray(value: unknown): readonly string[] {
  return Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === "string") : [];
}

/**
 * 🐢️ Classifies a batch of raw board-event rows (as seen straight off `drainEventsJson`, before
 * the transient-event filter/coalescer runs) into the subset worth mirroring imperatively into sibling
 * panes: latest node position per id (from `nodeMove` drag frames and `transformPreview` rotate frames), and the
 * live selection/preselect state (`select`/`preselectCancel` commit or restore selection and clear
 * preselect; `preselect` sets the live marquee highlight). Multiple rows of the same kind in one batch
 * collapse to the latest.
 */
export function collectBoardLiveMirrorMutations(rows: readonly BoardEventRow[]): BoardLiveMirrorMutations {
  const positionsById = new Map<string, { readonly id: string; readonly x: number; readonly y: number }>();
  let selectionIds: readonly string[] | null = null;
  let preselect: { readonly ids: readonly string[]; readonly removedIds: readonly string[] } | null = null;
  let clearPreselect = false;

  for (const row of rows) {
    const payload = row.payload as Record<string, unknown> | undefined;
    switch (row.name) {
      case "nodeMove": {
        const id = payload?.id;
        const x = payload?.x;
        const y = payload?.y;
        if (typeof id === "string" && typeof x === "number" && typeof y === "number") positionsById.set(id, { id, x, y });
        break;
      }
      case "transformPreview": {
        const moves = payload?.moves;
        if (!Array.isArray(moves)) break;
        for (const move of moves as readonly Record<string, unknown>[]) {
          const id = move.id;
          const x = move.x;
          const y = move.y;
          if (typeof id === "string" && typeof x === "number" && typeof y === "number") positionsById.set(id, { id, x, y });
        }
        break;
      }
      case "preselect": {
        preselect = { ids: stringArray(payload?.ids), removedIds: stringArray(payload?.removedIds) };
        clearPreselect = false;
        break;
      }
      case "preselectCancel": {
        selectionIds = stringArray(payload?.ids);
        preselect = null;
        clearPreselect = true;
        break;
      }
      case "select": {
        selectionIds = stringArray(payload?.ids);
        preselect = null;
        clearPreselect = true;
        break;
      }
      default:
        break;
    }
  }

  return { positions: [...positionsById.values()], selectionIds, preselect, clearPreselect };
}
//#endregion BoardEvents
//#endregion 🔖️Board2dHost
