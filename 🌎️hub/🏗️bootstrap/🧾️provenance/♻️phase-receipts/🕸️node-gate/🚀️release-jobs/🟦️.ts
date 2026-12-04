/** 🚀️ Wires the release job phase nodes into the native build driver: every job with declared outputs becomes a resumable node (reuse when its receipt and output witness hold),
 * every other job keeps running; an ungated prerequisite still invalidates its gated dependents through the inputs of the node.
 * @see ../🟦️.ts
 * @see ../../💾️disk-store/🟦️.ts
 * @see ../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
 */
import { lstatSync, readdirSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { createHash } from "node:crypto";
import type { PhaseStoreV1 } from "../../🟦️.ts";
import { measureOutputMembersV1, phaseNodesFromJobsV1, sha256HexV1, withNodeGateV1, type NodeDecisionV1, type PhaseNodeV1 } from "../🟦️.ts";

export const RELEASE_JOB_OUTPUTS_V1: Readonly<Record<string, readonly string[]>> = schema.properties.outputs.const;

export type ReleaseJobV1 = Readonly<{ id: string; cwd: string; command: readonly string[]; after: readonly string[]; profile: string; target: string; workerProtocol: string; environment?: Readonly<Record<string, string>> }>;
export type ReleaseJobPhasesV1 = Readonly<{ begin(job: ReleaseJobV1): Promise<NodeDecisionV1> }>;
export type ReleaseNodeSpecV1 = Readonly<{ id: string; after: readonly string[]; roots: readonly string[]; recipe: string }>;

/** 🌳️ Digest of path, size and mtime of every source file under the roots; build output (`dist`, `target`, `node_modules`, `.git`, `🗑️generated`) never keys a job. */
export function releaseSourceDigestV1(roots: readonly string[]): string {
  const hash = createHash("sha256"), skip = new Set([".git", "node_modules", "target", "dist", "🗑️generated"]);
  const walk = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))) {
      if (skip.has(entry.name)) continue;
      const path = join(directory, entry.name);
      if (entry.isDirectory()) walk(path); else { const stat = lstatSync(path); hash.update(`${path}\0${stat.size}\0${stat.mtimeMs}\n`); }
    }
  };
  for (const root of roots) try { walk(root); } catch { hash.update(`${root}\0missing\n`); }
  return hash.digest("hex");
}

const prerequisites = (jobs: readonly ReleaseJobV1[], job: ReleaseJobV1, seen = new Set<string>()): ReleaseJobV1[] => {
  const byId = new Map(jobs.map(row => [row.id, row] as const));
  for (const reference of job.after) {
    const id = reference.startsWith("job:") ? reference.slice(4) : reference, parent = byId.get(id);
    if (parent && !seen.has(id)) { seen.add(id); prerequisites(jobs, parent, seen); }
  }
  return [...seen].map(id => byId.get(id)!);
};

/** 🧮️ The gated nodes of a job list: ids, gated prerequisites and the source roots whose digest keys the node (own root plus every ungated prerequisite root), canonical order. */
export function releaseNodeSpecsV1(jobs: readonly ReleaseJobV1[], outputs: Readonly<Record<string, readonly string[]>>): ReleaseNodeSpecV1[] {
  const gated = (id: string) => Object.hasOwn(outputs, id);
  const reachableGated = (job: ReleaseJobV1): string[] => {
    const direct = new Set<string>(), walk = (row: ReleaseJobV1) => {
      for (const reference of row.after) {
        const id = reference.startsWith("job:") ? reference.slice(4) : reference, parent = jobs.find(candidate => candidate.id === id);
        if (!parent) continue;
        if (gated(id)) direct.add(id); else walk(parent);
      }
    };
    walk(job);
    return [...direct].sort();
  };
  return jobs.filter(job => gated(job.id)).map(job => ({
    id: job.id,
    after: reachableGated(job),
    roots: [...new Set([job.cwd, ...prerequisites(jobs, job).filter(parent => !gated(parent.id)).map(parent => parent.cwd)])].sort(),
    recipe: JSON.stringify({ command: job.command, profile: job.profile, target: job.target, workerProtocol: job.workerProtocol, environment: Object.entries(job.environment ?? {}).sort() })
  })).sort((a, b) => (a.id < b.id ? -1 : 1));
}

export type ReleaseJobPhasesOptionsV1 = Readonly<{
  jobs: readonly ReleaseJobV1[]; store: PhaseStoreV1; generationId: string; toolchain: string; lockfileSha256: string;
  sourceDigest: (roots: readonly string[]) => string | Promise<string>; outputs?: Readonly<Record<string, readonly string[]>>; control?: Readonly<{ cancelled(): boolean }>;
}>;

/** 🔗️ Runs `body` with the `jobPhases` hook of the driver (undefined when no job declares outputs), under the store lease of the generation. */
export function withReleaseJobPhasesV1<T>(options: ReleaseJobPhasesOptionsV1, body: (jobPhases: ReleaseJobPhasesV1 | undefined) => Promise<T>): Promise<T> {
  const outputs = options.outputs ?? RELEASE_JOB_OUTPUTS_V1, specs = releaseNodeSpecsV1(options.jobs, outputs);
  if (!specs.length) return body(undefined);
  const byId = new Map(specs.map(spec => [spec.id, spec] as const)), roots = new Map(options.jobs.map(job => [job.id, job.cwd] as const));
  const measure = (id: string) => measureOutputMembersV1(resolve(roots.get(id)!), outputs[id]!, async path => sha256HexV1(await readFile(path)));
  return Promise.all(specs.map(async spec => [spec.id, sha256HexV1(String(await options.sourceDigest(spec.roots)))] as const)).then(rows => {
    const inputs = new Map(rows), targets = new Map(options.jobs.map(job => [job.id, job.target] as const));
    const nodes: PhaseNodeV1[] = phaseNodesFromJobsV1(specs.map(spec => ({ id: spec.id, after: spec.after.map(id => `job:${id}`) })), id => ({ inputHashes: [inputs.get(id)!], recipe: byId.get(id)!.recipe, lockfileSha256: options.lockfileSha256, toolchain: options.toolchain, target: targets.get(id)!, features: [] }));
    return withNodeGateV1(options.store, options.generationId, nodes, measure, gate => body({ begin: async job => (byId.has(job.id) ? gate.begin(job.id) : { reused: false, settle: async () => "" }) }), options.control);
  });
}
