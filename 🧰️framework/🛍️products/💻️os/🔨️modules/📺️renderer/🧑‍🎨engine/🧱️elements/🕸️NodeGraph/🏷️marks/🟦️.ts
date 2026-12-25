/** 🏷️ What the browser side of a node graph reads from a scene's marks: one resolved mark per target and the engine's port addresses.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The tones, their precedence and the record are the scene's.
 */

import { NODE_GRAPH_MARK_TONES, type NodeGraphMark, type NodeGraphNodeRecord, type NodeGraphScene } from "@semio-tech/framework";
import { authoredFlowChannel } from "../🧰️graph-core/🟦️.ts";

/** 🗂️ The strongest tone of every marked target and its distinct labels in precedence order. */
export function resolveNodeGraphMarks(marks: readonly NodeGraphMark[] | undefined): ReadonlyMap<string, NodeGraphMark> {
  const rank = (mark: NodeGraphMark) => NODE_GRAPH_MARK_TONES.indexOf(mark.tone);
  const sorted = (marks ?? []).filter((mark) => mark.target && rank(mark) >= 0).sort((left, right) => rank(left) - rank(right));
  const resolved = new Map<string, NodeGraphMark>();
  const labels = new Map<string, Set<string>>();
  for (const mark of sorted) {
    const texts = labels.get(mark.target) ?? new Set<string>();
    if (mark.label) texts.add(mark.label);
    labels.set(mark.target, texts);
    const tone = resolved.get(mark.target)?.tone ?? mark.tone;
    resolved.set(mark.target, { target: mark.target, tone, ...(texts.size > 0 ? { label: [...texts].join("; ") } : {}) });
  }
  return resolved;
}

/** 🔌️ The marks a Flow session paints: `{nodeId}@{portId}` targets become the engine's authored channel codes. */
export function flowMarksJson(scene: Pick<NodeGraphScene, "marks"> & { readonly nodes?: readonly NodeGraphNodeRecord[] }): string {
  return JSON.stringify(
    (scene.marks ?? []).map((mark) => {
      const at = mark.target.indexOf("@");
      if (at < 0) return mark;
      const nodeId = mark.target.slice(0, at);
      const channel = authoredFlowChannel(scene.nodes ?? [], nodeId, mark.target.slice(at + 1));
      return channel ? { ...mark, target: `${nodeId}@${channel.port}` } : mark;
    }),
  );
}
