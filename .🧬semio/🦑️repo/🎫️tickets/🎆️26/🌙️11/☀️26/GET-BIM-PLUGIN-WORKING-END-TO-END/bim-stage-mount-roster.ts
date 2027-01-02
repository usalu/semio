import { readFile, writeFile, mkdir } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";

const base = join(import.meta.dirname, "🗑️generated/bim-mount-worker-frozen-stage");
const out = join(import.meta.dirname, "🗑️generated/bim-mount-roster-stage");
const digest = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
const bytes = await readFile(join(base, "review.json"));
if (digest(bytes) !== "cd209611d85c809d17ac4ddecd9ba38406d954df89be3f64354ff8e6bc6658ef") throw Error("Worker stage changed");
const review = JSON.parse(bytes.toString());
const replace = (value: string, before: string, after: string) => {
  if (value.split(before).length !== 2) throw Error("Missing or repeated source anchor");
  return value.replace(before, after);
};
await mkdir(out, { recursive: true });
for (const row of review.changes) {
  let source = await readFile(join(base, row.after), "utf8");
  if (digest(source) !== row.after) throw Error("Worker object changed");
  if (row.path.endsWith("🪟️mount/🟦️.ts")) source += `
export type MountAdmission = "ready" | "roster-not-ready" | "owner-retired" | "kind-invalid";
/** 🪟 Classifies admission without mistaking an asynchronous roster for ownership. */
export function mountAdmission(input: { currentOwner: boolean; type: "mount" | "close"; windowId: string; kind: string; windows: ReadonlyMap<string, string>; kinds: ReadonlySet<string> }): MountAdmission {
  if (!input.currentOwner) return "owner-retired";
  if (input.type === "close") return "ready";
  if (!input.kinds.has(input.kind)) return "kind-invalid";
  return input.windows.get(input.windowId) === input.kind ? "ready" : "roster-not-ready";
}
/** 🚦 Carries a retryable roster observation or a terminal admission failure. */
export class MountAdmissionError extends Error {
  constructor(readonly admission: Exclude<MountAdmission, "ready">) { super(admission); }
}
`;
  if (row.path.endsWith("🧷️actor-reservation/🗃️state/🟦️.ts")) {
    source = replace(source, 'import { MountReceiver, type MountMessageV1 }', 'import { MountReceiver, MountAdmissionError, mountAdmission, type MountMessageV1 }');
    source = replace(source,
      '    if (child === null || !this.ownsCurrentChild(child) || this.artifact.openClientInstanceId !== request.clientInstanceId || this.generation.toString() !== request.activationGeneration || this.scope.spaceId !== request.scope.spaceId || this.scope.documentId !== request.scope.documentId) throw Error("mount owner retired");\n    if (request.transition.type === "mount" && (this.observedWindows.get(request.transition.windowId) !== request.transition.kind || !this.windowKeys.has(request.transition.kind))) throw Error("mount roster mismatch");',
      '    const admission = mountAdmission({ currentOwner: child !== null && this.ownsCurrentChild(child) && this.artifact.openClientInstanceId === request.clientInstanceId && this.generation.toString() === request.activationGeneration && this.scope.spaceId === request.scope.spaceId && this.scope.documentId === request.scope.documentId, type: request.transition.type, windowId: request.transition.windowId, kind: request.transition.kind, windows: this.observedWindows, kinds: this.windowKeys });\n    if (admission !== "ready") throw new MountAdmissionError(admission);\n    if (child === null) throw new MountAdmissionError("owner-retired");');
  }
  new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  row.after = digest(source);
  await writeFile(join(out, row.after), source);
}
await writeFile(join(out, "review.json"), JSON.stringify({ ...review, baseWorkerReviewSha256: digest(bytes) }, null, 2) + "\n");
console.log("Staged " + review.changes.length + " Worker sources");
