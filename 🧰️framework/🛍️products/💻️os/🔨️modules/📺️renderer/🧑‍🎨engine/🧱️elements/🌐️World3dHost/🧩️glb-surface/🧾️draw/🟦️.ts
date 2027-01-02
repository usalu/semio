/** 🧾️ Observes actual renderable children of a committed GLB clone. */
import type { Object3D } from "@semio-tech/ui-react";

function submittedGlbVertices(geometry: Parameters<Object3D["onAfterRender"]>[3], group: unknown): number {
  const position = geometry.getAttribute("position");
  if (position === undefined) return 0;
  const buffer = geometry as typeof geometry & { isInstancedBufferGeometry?: boolean; instanceCount?: number };
  if (buffer.isInstancedBufferGeometry && (buffer.instanceCount ?? 0) < 1) return 0;
  const range = geometry.drawRange;
  const materialGroup = group as { start: number; count: number } | null;
  const start = Math.max(0, range.start, materialGroup?.start ?? 0);
  const end = Math.min(geometry.index?.count ?? position.count, range.start + range.count,
    materialGroup ? materialGroup.start + materialGroup.count : Infinity);
  return Number.isFinite(end - start) ? end - start : 0;
}

export function observeGlbDrawV1(root: Object3D, report: Object3D["onAfterRender"]): () => void {
  const hooks: { node: Object3D; prior: Object3D["onAfterRender"]; installed: Object3D["onAfterRender"] }[] = [];
  let active = true;
  root.traverse(node => {
    const kind = node as Object3D & { isMesh?: boolean; isLine?: boolean; isPoints?: boolean; isInstancedMesh?: boolean; count?: number };
    if (!kind.isMesh && !kind.isLine && !kind.isPoints) return;
    const minimumVertices = kind.isMesh ? 3 : kind.isLine ? 2 : 1;
    const prior = node.onAfterRender;
    const installed: Object3D["onAfterRender"] = function (this: Object3D, ...args) {
      const [, , , geometry, material, group] = args;
      const eligible = active && material.visible && material.colorWrite &&
        (!kind.isInstancedMesh || (kind.count ?? 0) > 0) &&
        submittedGlbVertices(geometry, group) >= minimumVertices;
      prior.apply(this, args);
      if (eligible && active) report.apply(this, args);
    };
    node.onAfterRender = installed;
    hooks.push({ node, prior, installed });
  });
  return () => {
    if (!active) return;
    active = false;
    for (const { node, prior, installed } of hooks) if (node.onAfterRender === installed) node.onAfterRender = prior;
  };
}
