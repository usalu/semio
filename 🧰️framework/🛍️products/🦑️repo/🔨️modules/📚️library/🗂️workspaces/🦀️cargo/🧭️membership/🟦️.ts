import { lstatSync } from "node:fs";
import { resolve } from "node:path";
import { fleetDeletionsSyncV1 } from "../../../../🤝️shared-worktree/🔁️replica/🪦️deletion-query/🟦️.ts";
import { sayWorkspacesV1 } from "../../📖️texts/🟦️.ts";

const said = new Set<string>();

/** ✋️ The unlisted member manifests that must not be listed: leftovers of packages the fleet deleted, or all of them while the replica cannot be asked. Says one line per held manifest once per process and never touches the files. */
export function cargoHeldMembersV1(root: string, unlisted: readonly string[]): ReadonlySet<string> {
  if (!unlisted.length) return new Set();
  const answer = fleetDeletionsSyncV1(root, unlisted.map(path => ({ path, writtenMs: lstatSync(resolve(root, path)).mtimeMs })));
  if (answer.kind === "no-replica") return new Set();
  const held = answer.kind === "answered" ? answer.deleted : new Set(unlisted);
  for (const path of held) {
    const line = `${resolve(root, path)}\0${answer.kind}`;
    if (said.has(line)) continue;
    said.add(line);
    if (answer.kind === "answered") sayWorkspacesV1("cargo.member-deleted-leftover", { path }, "warn");
    else sayWorkspacesV1("cargo.member-deletion-unknown", { path, reason: answer.reason }, "warn");
  }
  return held;
}

/** 🧭️ One typed disagreement between the authored `members`/`exclude` of a Cargo workspace and the crate manifests on disk.
 * @see ./🧬️schema/🔣️.json */
export type CargoMembershipFindingV1 =
  | Readonly<{ kind: "missing"; workspace: string; member: string }>
  | Readonly<{ kind: "dangling"; workspace: string; member: string; reason: "absent" | "not-admitted" }>
  | Readonly<{ kind: "duplicate-name"; workspace: string; name: string; manifests: readonly string[] }>
  | Readonly<{ kind: "nameless"; workspace: string; manifest: string }>
  | Readonly<{ kind: "order"; workspace: string }>
  | Readonly<{ kind: "exclude-missing"; workspace: string; entry: string }>;

/** 🧬️ The language-neutral report envelope of a membership verification. */
export type CargoMembershipReportV1 = Readonly<{ schema: "semio.repository.cargo-membership-findings/v1"; findings: readonly CargoMembershipFindingV1[] }>;

/** 🩹️ Names the findings that regeneration cannot repair: two crates claiming one name or a manifest without a name need a human decision. */
export const cargoMembershipUnhealableV1 = (findings: readonly CargoMembershipFindingV1[]): readonly CargoMembershipFindingV1[] => findings.filter(finding => finding.kind === "duplicate-name" || finding.kind === "nameless");

/** 📋️ Wraps findings in the schema-owned envelope, ordered deterministically by workspace, kind and subject. */
export function cargoMembershipReportV1(findings: readonly CargoMembershipFindingV1[]): CargoMembershipReportV1 {
  const key = (finding: CargoMembershipFindingV1): string => JSON.stringify([finding.workspace, finding.kind, (finding as { member?: string }).member ?? (finding as { name?: string }).name ?? (finding as { manifest?: string }).manifest ?? (finding as { entry?: string }).entry ?? ""]);
  return { schema: "semio.repository.cargo-membership-findings/v1", findings: [...findings].sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0)) };
}

/** 📢️ Says each finding as one catalog line in the resolved language at the CLI boundary. */
export function sayCargoMembershipFindingsV1(findings: readonly CargoMembershipFindingV1[]): void {
  for (const finding of findings) {
    const { kind, ...values } = finding;
    sayWorkspacesV1(`cargo.membership-${kind}` as never, { ...values, ...("manifests" in finding ? { manifests: finding.manifests.join(", ") } : {}) } as never, "error");
  }
}
