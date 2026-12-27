import { resolve } from "node:path";

import { planBuildTasksV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧮️task-model/🟦️.ts";

const target = "@semio-tech/framework-os-dev:build-shooting-react-release";
const graphPath = process.argv[2];
if (!graphPath) throw Error("Supply the retained React release graph path.");

const graph = await Bun.file(resolve(graphPath)).json();
const roots = graph.admission?.selection?.roots;
if (graph.admission?.selection?.kind !== "closure" || roots?.length !== 1 || `${roots[0].project}:${roots[0].target}` !== target) {
  throw Error("Expected the retained graph for the exact React release selection.");
}

const plan = planBuildTasksV1(graph, { tasks: [target], authority: "release" });
const completed = new Set<string>();
const orderedTargets: string[] = [];
for (const task of Object.values(plan.tasks)) {
  if (!task.dependencies.every(dependency => completed.has(dependency)) || task.configuration !== "release") {
    throw Error(`Invalid release order or configuration for ${task.id}.`);
  }
  orderedTargets.push(task.id);
  completed.add(task.id);
}
if (orderedTargets.length !== 29 || orderedTargets.at(-1) !== `${target}:release`) {
  throw Error("Expected the 29-task React release plan used for the verification.");
}
for (const task of orderedTargets) console.log(task);
