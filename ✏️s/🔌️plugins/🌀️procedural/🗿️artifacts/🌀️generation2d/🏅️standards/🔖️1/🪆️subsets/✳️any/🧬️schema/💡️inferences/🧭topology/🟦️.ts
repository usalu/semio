/** 🧭 `topology` — DAG shape of `fixture`'s widget/synapse graph, derived from `fixture`. */

export interface Generation2dTopology {
  nodeCount: number;
  /** 🔗️ Synapses whose two ends are widgets. */
  edgeCount: number;
  topoOrder: string[];
  depth: number;
  cycleFree: boolean;
}
