import { useCallback, useMemo, useState } from "../../⚛️react-port/🟦️.ts";
import { useTranslation } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { parseSelectionIds } from "../../🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import { outlineSearchTextV1, type CanvasOutlineV1, type SelectionOutlineSearchV1 } from "../../📐️Canvas2dHost/🌳️outline/🟦️.tsx";
import type { BoardCore5 } from "../🖱️board-context-menu-and-drop/🟦️.ts";
import { BOARD_OUTLINE_PAGE_SIZE, boardOutlineDuplicateIds, boardOutlineRows, boardOutlineSelection, searchBoardOutlineRows } from "./🟦️.ts";

const PAGE = BOARD_OUTLINE_PAGE_SIZE;
const NO_SELECTION = new Set<string>();
const NO_ROWS: BoardCore5["boardVitals"]["outlineRows"] = [];

/** 🌳️ Projects the accepted board snapshot into a bounded local selection outline. */
export function useBoardOutline(core: BoardCore5) {
  const locale = useTranslation().i18n.language ?? "";
  const [offset, setOffset] = useState(0);
  const scene = core.scene;
  const selectable = scene?.interactive === true && (scene.selectableNodes !== false || scene.selectableEdges !== false || scene.selectableHandles !== false);
  const readOnly = scene?.browse === true && !selectable;
  const rows = useMemo(() => readOnly ? core.boardVitals.outlineRows : selectable ? boardOutlineRows(core.boardVitals.outlineRows, { nodes: scene?.selectableNodes !== false, edges: scene?.selectableEdges !== false, handles: scene?.selectableHandles !== false }) : NO_ROWS, [core.boardVitals.outlineRows, readOnly, selectable, scene?.selectableNodes, scene?.selectableEdges, scene?.selectableHandles]);
  const duplicateIds = useMemo(() => boardOutlineDuplicateIds(rows), [rows]);
  const findTarget = useCallback<SelectionOutlineSearchV1>((query, start, searchLocale, signal) => searchBoardOutlineRows(rows, query, start, searchLocale, signal, outlineSearchTextV1, undefined, undefined, duplicateIds), [rows, duplicateIds]);
  const selected = useMemo(() => readOnly ? NO_SELECTION : new Set(parseSelectionIds(core.effectiveSelectionJson)), [readOnly, core.effectiveSelectionJson]);
  const start = Math.min(Math.max(0, offset), Math.max(0, Math.floor((rows.length - 1) / PAGE) * PAGE));
  const local = (en: string, de: string) => localizedLabelTextV1({ en, de }, locale);
  const outline: CanvasOutlineV1 | null = (selectable || readOnly) && rows.length ? {
    mode: "mixed", domainId: scene?.domainId ?? "", label: local("Board elements", "Board-Elemente"),
    hint: readOnly ? local("Type to search all board elements. Arrows move and Escape returns to the board.", "Durch Tippen alle Board-Elemente durchsuchen. Pfeiltasten navigieren und Escape kehrt zum Board zurück.") : local("Type to search all selectable board elements. Arrows move, Space toggles, Enter selects, and Escape returns to the board.", "Durch Tippen alle auswählbaren Board-Elemente durchsuchen. Pfeiltasten navigieren, Leertaste schaltet um, Eingabe wählt aus und Escape kehrt zum Board zurück."),
    total: rows.length, offset: start, before: start ? rows[start - 1]!.id : null, after: start + PAGE < rows.length ? rows[start + PAGE]!.id : null,
    summary: readOnly ? local(rows.length + " elements", rows.length + " Elemente") : local(selected.size + " selected", selected.size + " ausgewählt"),
    page: { action: "boardOutlinePage", anchor: core.node.surfaceId, step: PAGE, earlier: local("Earlier", "Zurück"), later: local("Later", "Weiter") },
    rows: rows.slice(start, start + PAGE).map(row => ({ ...row, label: row.label + " (" + local(row.granularity === "node" ? "Node" : row.granularity === "edge" ? "Edge" : "Port", row.granularity === "node" ? "Knoten" : row.granularity === "edge" ? "Kante" : "Port") + ")" + (duplicateIds.has(row.id) ? local(" — ID: ", " — Kennung: ") + row.id : ""), selected: selected.has(row.id) })),
  } : null;
  const onAction = (action: string, args: Record<string, unknown>) => {
    if (action === "boardOutlinePage" && typeof args.offset === "number" && Number.isInteger(args.offset)) { setOffset(Math.max(0, args.offset)); return; }
    if (action !== "interactionSelect" || readOnly || !scene?.interactive || (args.merge !== "replace" && args.merge !== "invertive") || typeof args.targets !== "string") return;
    try {
      const targets: unknown = JSON.parse(args.targets);
      if (!Array.isArray(targets) || targets.length !== 1) return;
      const target = targets[0] as { id?: unknown; granularity?: unknown };
      if (typeof target.id !== "string") return;
      const domain = core.granularityByIdRef.current.get(target.id);
      if (domain !== target.granularity || !(domain === "node" ? scene.selectableNodes !== false : domain === "edge" ? scene.selectableEdges !== false : domain === "handle" ? scene.selectableHandles !== false : false)) return;
      const session = core.sessionRef.current;
      if (!session) return;
      const anchorIds = parseSelectionIds(core.selectionRef.current.json).filter(id => ["node", "edge", "handle"].includes(core.granularityByIdRef.current.get(id) ?? ""));
      const ids = boardOutlineSelection(anchorIds, target.id, args.merge);
      const json = JSON.stringify(ids);
      if (session.setSelectionIdsJsonSilent) session.setSelectionIdsJsonSilent(json);
      else session.setSelectionIdsJson(json);
      core.setLocalSelectionJson(json);
      core.scheduleRender();
      const payload = { ids, exitHighlightIds: [], ...(args.merge === "invertive" ? { anchorIds, gestureMergeMode: args.merge } : {}) };
      core.dispatch("applyBoardEvents", { ...(core.windowInstanceId == null ? {} : { windowId: core.windowInstanceId }), eventsJson: JSON.stringify([{ name: "select", payload }]) });
    } catch { return; }
  };
  return { outline, onAction, findTarget, readOnly, onLeave: () => core.canvasRef.current?.focus({ preventScroll: true }) };
}
