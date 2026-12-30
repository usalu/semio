/** 🛂 A constrained review model: proofs are placeholders, not values trusted from a publisher. */
export type CausalRejoinCase = {
  name:string; scoped:boolean; postCut:boolean; frozen:boolean; complete:boolean;
  allReaders:boolean; snapshotSafe:boolean; basisTrusted:boolean;
  head:{kind:string; sha:string|null}; event:{kind:string; sha:string|null; base:string|null}; expected:string;
};

/** 🧱 Defer keeps the event and its cursor pending; apply requires an externally fenced interval. */
export function decide(c: CausalRejoinCase): "existing"|"defer"|"apply" {
  if (typeof c.scoped !== "boolean" || typeof c.postCut !== "boolean") return "defer";
  if (!c.scoped || !c.postCut) return "existing";
  if (c.frozen !== true || c.complete !== true || c.allReaders !== true || c.snapshotSafe !== true || c.basisTrusted !== true) return "defer";
  if (c.head.kind !== "put" || c.event.kind !== "put" || c.head.sha === null || c.event.sha === null) return "defer";
  if (c.event.sha === c.head.sha) return "defer";
  return c.event.base === c.head.sha ? "apply" : "defer";
}
