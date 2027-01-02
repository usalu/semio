import type { Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";
import { editorCanvasOwnsKey } from "../../⌨️editor-input/🟦️.ts";

/** 🎲️ A board consumes a chord only when its own session changes. */
export function applyBoardKey(canvas: HTMLCanvasElement | null, event: KeyboardEvent, session: Pick<Board2dWasmSession, "brushCycleCandidate" | "cancelAreaSelect">, inside: boolean, armed: boolean, ownsMenu: boolean): "pass" | "cancel" | "next" | "previous" {
  if (event.key !== "Escape" && event.key !== "Tab") return "pass";
  if (event.ctrlKey || event.metaKey || event.altKey || !editorCanvasOwnsKey(canvas, event)) return "pass";
  if (event.key === "Escape") {
    if (!inside || !session.cancelAreaSelect?.()) return "pass";
    event.preventDefault();
    return "cancel";
  }
  if (!(armed ? inside : ownsMenu) || !session.brushCycleCandidate?.(!event.shiftKey)) return "pass";
  event.preventDefault();
  return event.shiftKey ? "previous" : "next";
}

