/** 🕸️ Node-level resumable release builds: every release job is one phase node keyed by its inputs and the receipt ids of the nodes it follows,
 * so a retry after a late failure rebuilds only the nodes whose key or output changed and reuses every other one.
 * @see ../🟦️.ts
 * @see ../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
 */
import { createHash } from "node:crypto";
import { lstat, readdir } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { canonicalPhaseJsonV1, phaseReceiptRejectionV1, sealPhaseReceiptV1, type PhaseKeyInputV1, type PhaseStoreV1 } from "../🟦️.ts";

export type PhaseNodeV1 = Readonly<{ id: string; after: readonly string[]; inputHashes: readonly string[]; recipe: string; lockfileSha256: string; toolchain: string; target: string; features: readonly string[] }>;
export type NodeMeasureV1 = (id: string) => Promise<Uint8Array | null>;
export type NodeDecisionV1 = Readonly<{ reused: true; receiptId: string }> | Readonly<{ reused: false; settle(): Promise<string> }>;
export type NodeGateReportV1 = Readonly<{ reused: readonly string[]; rebuilt: readonly string[]; rejected: readonly Readonly<{ phase: string; reason: string }>[] }>;
export type NodeGateV1 = Readonly<{ begin(id: string): Promise<NodeDecisionV1>; report(): NodeGateReportV1 }>;

const bytes = (text: string) => new TextEncoder().encode(text);

/** 📐️ Orders nodes so that every node follows the nodes it names; unknown, cyclic or duplicate nodes are refused. */
export function orderPhaseNodesV1(nodes: readonly PhaseNodeV1[]): PhaseNodeV1[] {
  const byId = new Map(nodes.map(node => [node.id, node] as const));
  if (byId.size !== nodes.length) throw new Error("Unique phase nodes required");
  const ordered: PhaseNodeV1[] = [], state = new Map<string, "open" | "done">();
  const visit = (id: string): void => {
    const node = byId.get(id);
    if (!node) throw new Error(`Unknown phase node: ${id}`);
    if (state.get(id) === "done") return;
    if (state.get(id) === "open") throw new Error(`Cyclic phase node: ${id}`);
    state.set(id, "open");
    for (const after of node.after) visit(after);
    state.set(id, "done");
    ordered.push(node);
  };
  for (const node of nodes) visit(node.id);
  return ordered;
}

/** 📏️ The canonical output manifest of declared members (files or directories, relative to `root`): path, sha256 and size of every regular file;
 * `null` when a member is missing, empty, a link or another kind, so a half-written output is never a witness. */
export async function measureOutputMembersV1(root: string, members: readonly string[], digest: (path: string) => Promise<string>): Promise<Uint8Array | null> {
  const files: { path: string; sha256: string; bytes: number }[] = [];
  const walk = async (path: string): Promise<boolean> => {
    const stat = await lstat(path).catch(() => null);
    if (!stat) return false;
    if (stat.isFile()) { files.push({ path: relative(root, path).split(sep).join("/"), sha256: await digest(path), bytes: stat.size }); return true; }
    if (!stat.isDirectory()) return false;
    let any = false;
    for (const entry of (await readdir(path)).sort()) any = (await walk(join(path, entry))) || any;
    return any;
  };
  for (const member of members) if (!await walk(join(root, member))) return null;
  files.sort((left, right) => Buffer.compare(Buffer.from(left.path), Buffer.from(right.path)));
  return bytes(canonicalPhaseJsonV1(files));
}

/** 🚪️ Gate over declared nodes for one generation. `begin` answers reuse (a valid receipt for the exact key, its prerequisites' current receipt ids and
 * the measured output) or hands back `settle`, which seals the freshly measured output after the job succeeded. Corrupt, missing, stale, tampered and
 * mixed-generation receipts are rejected and reported, then rebuilt. Nodes whose prerequisites were rebuilt to another output change key and rebuild too. */
export function nodeGateV1(store: PhaseStoreV1, generationId: string, declared: readonly PhaseNodeV1[], measure: NodeMeasureV1, control: Readonly<{ cancelled(): boolean }> = { cancelled: () => false }): NodeGateV1 {
  const nodes = new Map(orderPhaseNodesV1(declared).map(node => [node.id, node] as const));
  const ids = new Map<string, string>(), reused: string[] = [], rebuilt: string[] = [], rejected: { phase: string; reason: string }[] = [];
  return {
    async begin(id) {
      if (control.cancelled()) throw new Error("phase run cancelled");
      const node = nodes.get(id);
      if (!node) throw new Error(`Unknown phase node: ${id}`);
      const prerequisiteReceiptIds = node.after.map(after => {
        const receipt = ids.get(after);
        if (!receipt) throw new Error(`Phase prerequisite not settled: ${after} before ${id}`);
        return receipt;
      });
      const key: PhaseKeyInputV1 = { generationId, phase: id, inputHashes: node.inputHashes, recipe: node.recipe, lockfileSha256: node.lockfileSha256, toolchain: node.toolchain, target: node.target, features: [...node.features].sort(), prerequisiteReceiptIds };
      const stored = await store.readReceipt(id), reason = phaseReceiptRejectionV1(stored, key, stored === null ? null : await measure(id));
      if (reason === null) {
        const receiptId = JSON.parse(stored!).receiptId as string;
        ids.set(id, receiptId); reused.push(id);
        return { reused: true, receiptId };
      }
      if (reason !== "missing-receipt") rejected.push({ phase: id, reason });
      return {
        reused: false,
        async settle() {
          const output = await measure(id);
          if (output === null) throw new Error(`Job output members missing: ${id}`);
          const receipt = sealPhaseReceiptV1(key, output);
          await store.writeReceipt(id, canonicalPhaseJsonV1(receipt), output);
          ids.set(id, receipt.receiptId); rebuilt.push(id);
          return receipt.receiptId;
        },
      };
    },
    report: () => Object.freeze({ reused: [...reused], rebuilt: [...rebuilt], rejected: [...rejected] }),
  };
}

/** 🔒️ Runs `work` under the store lease so two owners never interleave receipts of one generation. */
export function withNodeGateV1<T>(store: PhaseStoreV1, generationId: string, declared: readonly PhaseNodeV1[], measure: NodeMeasureV1, work: (gate: NodeGateV1) => Promise<T>, control?: Readonly<{ cancelled(): boolean }>): Promise<T> {
  return store.withLease(() => work(nodeGateV1(store, generationId, declared, measure, control)));
}

/** 🏷️ Release job references (`job:<id>`) as node ids; references to anything else are not nodes and are dropped. */
export function phaseNodesFromJobsV1(jobs: readonly Readonly<{ id: string; after: readonly string[] }>[], describe: (id: string) => Omit<PhaseNodeV1, "id" | "after">): PhaseNodeV1[] {
  return jobs.map(job => ({ id: job.id, after: job.after.filter(after => after.startsWith("job:")).map(after => after.slice(4)), ...describe(job.id) }));
}

export const sha256HexV1 = (text: string | Uint8Array): string => createHash("sha256").update(text).digest("hex");
