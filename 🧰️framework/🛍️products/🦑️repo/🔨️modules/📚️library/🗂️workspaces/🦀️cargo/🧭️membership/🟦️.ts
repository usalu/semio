import { sayWorkspacesV1 } from "../../📖️texts/🟦️.ts";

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
