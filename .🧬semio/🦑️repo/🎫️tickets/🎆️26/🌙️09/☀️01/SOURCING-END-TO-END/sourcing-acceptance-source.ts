import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const ingress = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
const sha256 = /^[a-f0-9]{64}$/u;

export function sourcingAcceptanceCutV1(digest: string | undefined) {
  if (digest === undefined) return;
  assert.match(digest, sha256, "Exact retained source digest required");
  return { version: 1 as const, sourceDigest: digest };
}
export type SourcingAcceptanceCutV1 = ReturnType<typeof sourcingAcceptanceCutV1>;
type Source = Readonly<{ sourceRoot: string; ingressFile: string; ingressSha256: string }>;

export function sourcingIngressManifestMatchesV1(value: unknown, digest: string): boolean {
  if (!sha256.test(digest) || !value || typeof value !== "object" || !("rows" in value) || !Array.isArray(value.rows)) return false;
  const rows = value.rows.filter(row => Array.isArray(row) && row[0] === ingress);
  return rows.length === 1 && rows[0][1] === digest;
}

export async function withSourcingAcceptanceSourceV1<T>(workspace: string, cut: SourcingAcceptanceCutV1, body: (source: Source) => Promise<T>, signal = new AbortController().signal): Promise<T> {
  const readIngress = async (sourceRoot: string) => {
    const ingressFile = join(sourceRoot, ingress);
    const ingressSha256 = createHash("sha256").update(await readFile(ingressFile, { signal })).digest("hex");
    return { sourceRoot, ingressFile, ingressSha256 };
  };
  if (!cut) return body(await readIngress(workspace));
  const module = join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
  const { checkoutSnapshotBaseOfV1, checkoutSnapshotIdV1, checkoutSnapshotProvesV1, withExistingCheckoutSnapshotV1 } = await import(module);
  const id = checkoutSnapshotIdV1(cut.sourceDigest);
  const root = join(checkoutSnapshotBaseOfV1(workspace, id), id);
  return withExistingCheckoutSnapshotV1(workspace, root, signal, async (held: { digest: string; root: string }) => {
    assert.equal(held.digest, cut.sourceDigest, "Retained source digest changed");
    const source = await readIngress(held.root);
    assert.deepEqual(await checkoutSnapshotProvesV1(held.root, [[ingress, source.ingressSha256]]), { proved: 1, missing: [], differing: [] });
    return body(source);
  });
}
