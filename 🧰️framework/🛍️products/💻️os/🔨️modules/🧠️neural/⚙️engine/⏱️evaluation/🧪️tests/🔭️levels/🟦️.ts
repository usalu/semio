/** 🔭️ A second reading of the level rule that counts the dispatches of the shared cases: a call runs again only while the deepest open level has nothing recorded, and then shares every node it recorded before. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";

type Cluster = { operators: number; [inner: string]: number | Cluster };

const inner = (cluster: Cluster): [string, Cluster][] => Object.entries(cluster).filter(([key]) => key !== "operators") as [string, Cluster][];

test.each(fixture.cases)("$id", ({ clusters, runs }) => {
  const root = { c: clusters.c as Cluster };
  let records = new Map<string, number>();
  let converged = false;
  for (const run of runs) {
    const open = run.open as string[];
    const covered = records.has(open.join("/"));
    const next = new Map<string, number>();
    let evaluated = converged ? 0 : (clusters.rest as number);
    const call = (id: string, cluster: Cluster, path: string[], shareable: boolean): void => {
      const depth = path.length - 1;
      const observed = open[depth] === id && path.slice(0, depth).every((step, at) => open[at] === step);
      const name = path.join("/");
      if (shareable && !(observed && !covered)) return;
      const baseline = records.has(name);
      evaluated += baseline ? 0 : cluster.operators;
      if (observed) next.set(name, cluster.operators);
      for (const [nested, body] of inner(cluster)) call(nested, body, [...path, nested], baseline);
    };
    for (const [id, body] of Object.entries(root)) call(id, body, [id], converged);
    for (const [name, count] of records) if (!next.has(name) && open.join("/").concat("/").startsWith(`${name}/`)) next.set(name, count);
    records = next;
    converged = true;
    expect([evaluated, Object.fromEntries(records)]).toEqual([run.evaluated, run.recorded]);
  }
});
