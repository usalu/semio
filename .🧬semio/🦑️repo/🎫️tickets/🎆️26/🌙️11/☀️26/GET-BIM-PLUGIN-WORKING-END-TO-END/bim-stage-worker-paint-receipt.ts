import { readFile, writeFile, mkdir } from "node:fs/promises";
import { join } from "node:path";
const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-mount-protocol");
const output = join(generated, "bim-worker-paint-receipt-stage");
const reviewBytes = await readFile(join(base, "review.json"));
const review = JSON.parse(reviewBytes.toString());
const sha = (s: string | Uint8Array) => Bun.SHA256.hash(s, "hex");
const replace = (s: string, a: string, b: string) => { if (s.split(a).length !== 2) throw Error(`Source anchor changed: ${a}`); return s.replace(a,b); };
const changes: {path:string;before:string;after:string;source:string;stage:string}[] = [];
await mkdir(output, {recursive:true});
async function edit(suffix: string, transform: (s:string)=>string) {
  const row = review.changes.find((row:{path:string}) => row.path.endsWith(suffix));
  if (!row) throw Error(`Missing source: ${suffix}`);
  const original = await readFile(join(base,row.after),"utf8");
  if (sha(original) !== row.after) throw Error(`Invalid source: ${suffix}`);
  const source = transform(original);
  new Bun.Transpiler({loader:"ts"}).transformSync(source);
  const after = sha(source);
  changes.push({path:row.path,before:row.after,after,source:"object",stage:"host"});
  await writeFile(join(output,after),source);
}
await edit("🩹️ui-patch-reconciliation/mount-paint.ts", source => {
  source = replace(source,"return (result: Result): void => {", "return (result: Result): readonly { mount: PaintMount; surface: string; revision: number }[] => {");
  source = replace(source,"    if (consumed) return;", "    if (consumed) return [];");
  source = replace(source,'patch.revision !== result.verdicts[i]?.revision)) return;', 'patch.revision !== result.verdicts[i]?.revision)) return [];');
  source = replace(source,"    for (let i = 0; i < patches.length; i++) {", "    const painted: { mount: PaintMount; surface: string; revision: number }[] = [];\n    for (let i = 0; i < patches.length; i++) {");
  source = replace(source,'      if (mount && verdict.outcome === "acknowledged") receiver?.paint(mount, verdict.revision);','      if (mount && verdict.outcome === "acknowledged" && receiver?.paint(mount, verdict.revision)) painted.push({ mount, surface: verdict.surface, revision: verdict.revision });');
  return replace(source,"    }\n  };", "    }\n    return painted;\n  };");
});
await edit("🩹️ui-patch-reconciliation/🟦️.ts", source => replace(source,"        acknowledgeMountPaint(result);", '        for (const painted of acknowledgeMountPaint(result)) post({ kind: "browser-actor-mount-paint", scope: offer.scope, clientInstanceId: this.session.artifact.openClientInstanceId, verifiedSurfaceId: offer.verifiedSurfaceId, activationGeneration: offer.activationGeneration, instanceId: offer.instanceId, receipt: offer.receipt, ...painted });'));
await edit("🧱️worker-wire/🪟️mount/🟦️.ts", source => `import { parseBrowserActorUiPatchResultV1 } from "../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts";\n` + source + `
export type MountPaintReceiptV1 = Readonly<{ kind: "browser-actor-mount-paint"; scope: Readonly<{ spaceId: string; documentId: string }>; clientInstanceId: string; verifiedSurfaceId: string; activationGeneration: string; instanceId: number; receipt: readonly number[]; mount: MountTransition; surface: string; revision: number }>;
/** 🖼️ Parses the exact Worker confirmation of an acknowledged mounted patch. */
export function parseMountPaintReceiptV1(raw: unknown): MountPaintReceiptV1 {
  const x = record(raw, ["kind", "scope", "clientInstanceId", "verifiedSurfaceId", "activationGeneration", "instanceId", "receipt", "mount", "surface", "revision"]);
  if (x.kind !== "browser-actor-mount-paint") throw Error("Invalid paint kind");
  const bound = parseMountMessageV1({ kind: "browser-actor-mount-transition", scope: x.scope, clientInstanceId: x.clientInstanceId, activationGeneration: x.activationGeneration, transition: x.mount }, "browser-actor-mount-transition");
  const result = parseBrowserActorUiPatchResultV1({ kind: "browser-actor-ui-patch-result", scope: x.scope, verifiedSurfaceId: x.verifiedSurfaceId, activationGeneration: x.activationGeneration, instanceId: x.instanceId, receipt: x.receipt, verdicts: [{ surface: x.surface, revision: x.revision, outcome: "acknowledged" }] });
  const verdict = result.verdicts[0]!;
  if (bound.transition.type !== "mount" || bound.transition.windowId !== verdict.surface || verdict.revision < 1) throw Error("Invalid paint mount");
  return { kind: "browser-actor-mount-paint", scope: bound.scope, clientInstanceId: bound.clientInstanceId, verifiedSurfaceId: result.verifiedSurfaceId, activationGeneration: result.activationGeneration, instanceId: result.instanceId, receipt: result.receipt, mount: bound.transition, surface: verdict.surface, revision: verdict.revision };
}
`);
await edit("📨️worker-messages/🟦️.ts", source => replace(replace(source,"MountMessageV1, MountRejectionV1", "MountMessageV1, MountRejectionV1, MountPaintReceiptV1"), "export type BackboneWorkerResponse =", "export type BackboneWorkerResponse =\n  | MountPaintReceiptV1"));
await edit("🧱️worker-wire/🟦️.ts", source => replace(replace(source,"parseMountMessageV1, parseMountRejectionV1", "parseMountMessageV1, parseMountRejectionV1, parseMountPaintReceiptV1"), '  if (parsed.kind === "browser-actor-mount-transition-ack")', '  if (parsed.kind === "browser-actor-mount-paint") return parseMountPaintReceiptV1(parsed);\n  if (parsed.kind === "browser-actor-mount-transition-ack")'));
const manifest = JSON.stringify({schema:"semio.bim.source-layer-review/v1", baseReviewSha256:sha(reviewBytes), changes},null,2)+"\n";
await writeFile(join(output,"review.json"),manifest);
console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
