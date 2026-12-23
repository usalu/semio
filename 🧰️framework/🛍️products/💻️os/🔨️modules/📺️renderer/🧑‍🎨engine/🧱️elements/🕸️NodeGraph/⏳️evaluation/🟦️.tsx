/** ⏳️ The evaluation of a graph as its surface states it: how many nodes are computed, a control that cancels while one runs and one that runs it again after a cancellation. A scene that names no evaluation actions shows nothing.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import * as React from "../../⚛️react-port/🟦️.ts";
import { type NodeGraphScene } from "@semio-tech/framework";

/** ⌨️ The chord that cancels a running evaluation, as `aria-keyshortcuts` writes it. */
export const EVALUATION_CANCEL_KEYS = "Shift+Escape";

export type GraphEvaluation = { readonly cancel: string; readonly run: string; readonly phase: "running" | "cancelled" | "idle"; readonly done: number; readonly total: number };

function parseObject(json: string | null | undefined): Record<string, unknown> {
  try {
    const value = json ? (JSON.parse(json) as unknown) : null;
    return value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

/** 🧮️ What the scene says about its evaluation: the actions from its capabilities, the counts from its node statuses. */
export function graphEvaluation(scene: Pick<NodeGraphScene, "capabilitiesJson" | "statusJson">): GraphEvaluation | null {
  const offered = parseObject(scene.capabilitiesJson).evaluation as { cancel?: unknown; run?: unknown; halted?: unknown } | undefined;
  if (typeof offered?.cancel !== "string" || typeof offered.run !== "string") return null;
  const statuses = Object.values(parseObject(scene.statusJson) as Record<string, { status?: string }>);
  const pending = statuses.filter((entry) => entry.status === "queued" || entry.status === "computing").length;
  return { cancel: offered.cancel, run: offered.run, phase: pending === 0 ? "idle" : offered.halted === true ? "cancelled" : "running", done: statuses.length - pending, total: statuses.length };
}

export type GraphEvaluationLabels = { readonly computing: string; readonly of: string; readonly cancel: string; readonly skipped: string; readonly run: string };

export function GraphEvaluationBar({ evaluation, labels, onAction }: { readonly evaluation: GraphEvaluation; readonly labels: GraphEvaluationLabels; readonly onAction: (action: string) => void }) {
  if (evaluation.phase === "idle") return null;
  const running = evaluation.phase === "running";
  const text = running ? `${labels.computing} ${evaluation.done} ${labels.of} ${evaluation.total}` : `${evaluation.total - evaluation.done} ${labels.skipped}`;
  return (
    <div data-graph-evaluation={evaluation.phase} className="absolute top-2 left-1/2 z-45 flex -translate-x-1/2 items-center gap-2 rounded bg-background px-2 py-1 text-xs text-foreground shadow">
      {running ? <progress aria-label={text} value={evaluation.done} max={evaluation.total} className="h-1 w-16" /> : null}
      <span>{text}</span>
      <button type="button" aria-keyshortcuts={running ? EVALUATION_CANCEL_KEYS : undefined} className="rounded px-2 py-0.5 hover:bg-active-base" onClick={() => onAction(running ? evaluation.cancel : evaluation.run)}>
        {running ? labels.cancel : labels.run}
      </button>
    </div>
  );
}
