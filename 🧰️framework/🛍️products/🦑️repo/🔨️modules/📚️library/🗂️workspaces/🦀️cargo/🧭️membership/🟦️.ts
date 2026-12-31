import reachSchema from "../../../🏗️build/🌐️remote-cache/🛜️store-reach/🧬️schema/🔣️.json" with {type:"json"};
import { machinePathV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { runToolSyncV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { storePathsV1 } from "../../../../🤝️shared-worktree/📒️journal/🟦️.ts";
import type { FleetAttestationV1 } from "../../../../🤝️shared-worktree/🩺️attest/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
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

/** 📇️ Which of the named files git holds in its index or in `HEAD`, asked without writing; all of them when git cannot be asked. */
function trackedV1(root: string, paths: readonly string[]): ReadonlySet<string> {
  const ask = (command: readonly string[]) => runToolSyncV1("git", ["--literal-pathspecs", ...command, "--", ...paths], { cwd: root, env: { ...process.env, GIT_OPTIONAL_LOCKS: "0" }, encoding: "utf8", timeout: 30_000 });
  try {
    const index = ask(["ls-files", "-z"]);
    if (index.status !== 0) return new Set(paths);
    const head = ask(["ls-tree", "-r", "-z", "--name-only", "HEAD"]);
    return new Set([index, head].flatMap(answer => answer.status === 0 ? answer.stdout.split("\0").filter(Boolean) : []));
  } catch { return new Set(paths); }
}

/** ⏳️ The listed member manifests that are absent here and must stay listed, because their deletion is not known: the newest fleet event of each is no delete, or the replica cannot be asked; without a replica git decides (a file in its index or `HEAD` stays), and a tree without either has nothing to wait for. Says one line per member once per process.
 * @see ./🧪️tests/🛬️not-arrived/🔣️.json */
export function cargoAwaitedMembersV1(root: string, manifest: string, absent: readonly string[]): ReadonlySet<string> {
  if (!absent.length) return new Set();
  const answer = fleetDeletionsSyncV1(root, absent.map(path => ({ path, writtenMs: 0 })));
  const awaited = answer.kind === "answered" ? new Set(absent.filter(path => !answer.deleted.has(path))) : answer.kind === "unreachable" ? new Set(absent) : existsSync(join(root, ".git")) ? trackedV1(root, absent) : new Set<string>();
  for (const path of awaited) {
    const line = `${resolve(root, path)}\0awaited`;
    if (said.has(line)) continue;
    said.add(line);
    sayWorkspacesV1("cargo.member-absent-stays", { manifest, path }, "warn");
  }
  return awaited;
}

const behindPolicy = schema.definitions.BehindPolicy.const;
/** 🐢️ Whether the attestation this machine's replica published says, freshly, that more files of the checkout wait to be applied than `maximumQueuedCheckout`. Without a replica, without a readable record or with an old one nothing is known and the answer is no.
 * @see ./🧬️schema/🔣️.json `BehindPolicy` */
export function cargoReplicaBehindV1(root: string, now: number = Date.now()): boolean {
  if (process.env.SEMIO_FLEET_STORE_ROOT === reachSchema.definitions.Policy.const.unreachableRoot) return false;
  let record: FleetAttestationV1;
  try {
    const machine = JSON.parse(readFileSync(machinePathV1(root, ".cache", "f", "machine.json"), "utf8")) as Readonly<{ storeRoot: string; originId: string }>;
    record = JSON.parse(readFileSync(join(storePathsV1(machine.storeRoot).origins, machine.originId, "attest.json"), "utf8")) as FleetAttestationV1;
  } catch { return false; }
  const waiting = record.queue?.checkout ?? 0;
  if (!(now - record.wallMs <= behindPolicy.maximumAgeMilliseconds) || waiting <= behindPolicy.maximumQueuedCheckout) return false;
  const line = `${resolve(root)}\0behind`;
  if (!said.has(line)) { said.add(line); sayWorkspacesV1("cargo.replica-behind", { events: waiting }, "warn"); }
  return true;
}

/** 🧭️ One typed disagreement between the authored `members`/`exclude` of a Cargo workspace and the crate manifests on disk.
 * @see ./🧬️schema/🔣️.json */
export type CargoMembershipFindingV1 =
  | Readonly<{ kind: "missing"; workspace: string; member: string }>
  | Readonly<{ kind: "dangling"; workspace: string; member: string; reason: "absent" | "not-admitted" }>
  | Readonly<{ kind: "duplicate-name"; workspace: string; name: string; manifests: readonly string[] }>
  | Readonly<{ kind: "nameless"; workspace: string; manifest: string }>
  | Readonly<{ kind: "order"; workspace: string }>
  | Readonly<{ kind: "exclude-missing"; workspace: string; entry: string }>
  | Readonly<{ kind: "listed-twice"; workspace: string; manifest: string; name: string; listings: readonly Readonly<{ workspace: string; entry: string }>[]; owner: string | null }>;

/** 🧬️ The language-neutral report envelope of a membership verification. */
export type CargoMembershipReportV1 = Readonly<{ schema: "semio.repository.cargo-membership-findings/v1"; findings: readonly CargoMembershipFindingV1[] }>;

/** 🩹️ Names the findings that regeneration cannot repair: two crates claiming one name, a manifest without a name, or a package two workspaces list without a decidable owner need a human decision. */
export const cargoMembershipUnhealableV1 = (findings: readonly CargoMembershipFindingV1[]): readonly CargoMembershipFindingV1[] => findings.filter(finding => finding.kind === "duplicate-name" || finding.kind === "nameless" || finding.kind === "listed-twice" && finding.owner === null);

/** 📋️ Wraps findings in the schema-owned envelope, ordered deterministically by workspace, kind and subject. */
export function cargoMembershipReportV1(findings: readonly CargoMembershipFindingV1[]): CargoMembershipReportV1 {
  const key = (finding: CargoMembershipFindingV1): string => JSON.stringify([finding.workspace, finding.kind, (finding as { member?: string }).member ?? (finding as { name?: string }).name ?? (finding as { manifest?: string }).manifest ?? (finding as { entry?: string }).entry ?? ""]);
  return { schema: "semio.repository.cargo-membership-findings/v1", findings: [...findings].sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0)) };
}

/** 📢️ Says each finding as one catalog line in the resolved language at the CLI boundary. */
export function sayCargoMembershipFindingsV1(findings: readonly CargoMembershipFindingV1[]): void {
  const manifest = (workspace: string): string => workspace === "." ? "Cargo.toml" : `${workspace}/Cargo.toml`, rows = (listings: readonly Readonly<{ workspace: string; entry: string }>[]): string => listings.map(row => `${manifest(row.workspace)}: ${JSON.stringify(row.entry)}`).join(", ");
  for (const finding of findings) {
    if (finding.kind === "listed-twice") {
      const wrong = finding.listings.filter(row => row.workspace !== finding.owner), pattern = wrong.some(row => /[*?[{]/u.test(row.entry));
      sayWorkspacesV1(`cargo.membership-${finding.owner === null ? "owner-undecided" : pattern ? "listed-twice-pattern" : "listed-twice"}` as never, { name: finding.name, manifest: finding.manifest, listings: rows(finding.listings), ...finding.owner === null ? {} : { owner: manifest(finding.owner), wrong: rows(wrong) } } as never, "error");
      continue;
    }
    const { kind, ...values } = finding;
    sayWorkspacesV1(`cargo.membership-${kind}` as never, { ...values, ...("manifests" in finding ? { manifests: finding.manifests.join(", ") } : {}) } as never, "error");
  }
}
