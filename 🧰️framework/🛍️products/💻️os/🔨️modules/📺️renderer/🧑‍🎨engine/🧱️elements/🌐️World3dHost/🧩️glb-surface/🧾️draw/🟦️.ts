/** 🧾️ Observes actual renderable children of a committed GLB clone. */
import type { Object3D } from "@semio-tech/ui-react";

export function observeGlbDrawV1(root: Object3D, report: Object3D["onAfterRender"]): () => void {
  const hooks: { node: Object3D; prior: Object3D["onAfterRender"]; installed: Object3D["onAfterRender"] }[] = [];
  let active = true;
  root.traverse(node => {
    const kind = node as Object3D & { isMesh?: boolean; isLine?: boolean; isPoints?: boolean };
    if (!kind.isMesh && !kind.isLine && !kind.isPoints) return;
    const prior = node.onAfterRender;
    const installed: Object3D["onAfterRender"] = function (this: Object3D, ...args) {
      prior.apply(this, args);
      if (active) report.apply(this, args);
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
