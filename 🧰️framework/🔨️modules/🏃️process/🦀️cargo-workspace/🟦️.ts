import {resolve} from "node:path";
import { SCRIPT_PROVIDERS_ENV, defineScriptProviderV1, loadScriptProviderSyncV1, loadScriptProviderV1 } from "../🔌️providers/🟦️.ts";
import type { ResourceLeaseControl } from "../🔒️leases/🟦️.ts";
import type { CargoLockOutcomeV1 } from "./🔒️lock/🟦️.ts";
export { cargoLockStaleFailureV1, cargoLockStaleOutputV1, cargoLockMissingCrateV1, CargoLockRefusedV1 } from "./🔒️lock/🟦️.ts";
export type { CargoLockOutcomeV1 } from "./🔒️lock/🟦️.ts";

/** 🧭️ Names the Cargo workspace that owns a package manifest. */
export type CargoWorkspaceScopeV1 = Readonly<{ directory: string; manifest: string; lock: string; memberManifests: readonly string[] }>;
/** 📦️ Names one current member package of a Cargo workspace. */
export type CargoWorkspacePackageV1 = Readonly<{ directory: string; manifest: string; name: string; workspace: string }>;
/** 🔎️ Names the kind of one input a preparation program observed. */
export type CargoPreparationInputKindV1 = "file" | "directory" | "presence" | "discovery";

/** 🔌️ Prepares Cargo workspaces and records the inputs and outputs a preparation program observes, under the repository's custody. */
export interface CargoWorkspaceProviderV1 {
  observeSource(...paths: string[]): void;
  observeInput(path: string, kind?: CargoPreparationInputKindV1, bytes?: string | Buffer, suffix?: string): void;
  observeOutput(path: string, bytes: string | Buffer): void;
  completeObservation(): void;
  prepareCapabilityLinks(repoRoot: string, ownerRoot: string, manifestRelative: string, linksRelative: string): number;
  runCapabilityContributionChecks(): number;
  repositoryPackages(root: string): readonly CargoWorkspacePackageV1[];
  workspaceForManifest(root: string, manifest: string): CargoWorkspaceScopeV1;
  prepareInvocation(root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, control: ResourceLeaseControl): Promise<void>;
}

/** 🔐️ Names the Cargo invocation whose workspace lockfile must be current and the caller authority that runs the refresh. */
export type CargoLockEnsureRequestV1 = Readonly<{ workspaceRoot: string; cwd: string; program: string; prefix: readonly string[]; args: readonly string[]; environment: Readonly<Record<string, string | undefined>>; control: ResourceLeaseControl; force: boolean; refresh?: boolean; lockCustody?: Readonly<{leaseDirectory:string;receiptWorkspace:string;immutable:boolean}> }>;

/** 🧷️ Names the port and the exact functions its implementation must expose. */
export const CARGO_WORKSPACE_PROVIDER_V1 = defineScriptProviderV1<CargoWorkspaceProviderV1>("cargo-workspace", ["observeSource", "observeInput", "observeOutput", "completeObservation", "prepareCapabilityLinks", "runCapabilityContributionChecks", "repositoryPackages", "workspaceForManifest", "prepareInvocation"]);
const sync = (): CargoWorkspaceProviderV1 => loadScriptProviderSyncV1(CARGO_WORKSPACE_PROVIDER_V1);
const observing = (): boolean => process.env[SCRIPT_PROVIDERS_ENV] !== undefined;

/** 👁️ Records source programs of a running preparation; a process without a designated repository observes nothing. */
export function observeCargoPreparationSourceV1(...paths: string[]): void { if (observing()) sync().observeSource(...paths); }
/** 📥️ Records one input of a running preparation; a process without a designated repository observes nothing. */
export function observeCargoPreparationInputV1(path: string, kind: CargoPreparationInputKindV1 = "file", bytes?: string | Buffer, suffix?: string): void { if (observing()) sync().observeInput(path, kind, bytes, suffix); }
/** 📹️ Records one output of a running preparation; a process without a designated repository observes nothing. */
export function observeCargoPreparationOutputV1(path: string, bytes: string | Buffer): void { if (observing()) sync().observeOutput(path, bytes); }
/** ✅️ Completes the observation of a running preparation. */
export function completeCargoPreparationObservationV1(): void { if (observing()) sync().completeObservation(); }
/** 🧩️ Links the Cargo capabilities an owner declares and returns how many targets it linked. */
export function prepareCargoCapabilityLinksV1(repoRoot: string, ownerRoot: string, manifestRelative: string, linksRelative: string): number { return sync().prepareCapabilityLinks(repoRoot, ownerRoot, manifestRelative, linksRelative); }
/** 🧪️ Checks the capability contributions and returns how many checks passed. */
export function runCargoCapabilityContributionChecks(): number { return sync().runCapabilityContributionChecks(); }
/** 🦑️ Inventories all current repository member packages. */
export function cargoRepositoryPackages(root: string): readonly CargoWorkspacePackageV1[] { return sync().repositoryPackages(root); }
/** 🦀️ Selects the nearest Cargo workspace for a package manifest. */
export function cargoWorkspaceForManifest(root: string, manifest: string): CargoWorkspaceScopeV1 { return sync().workspaceForManifest(root, manifest); }
/** 🛠️ Runs the preparation programs a Cargo invocation needs before it starts. */
export async function prepareCargoWorkspaceInvocation(root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, control: ResourceLeaseControl): Promise<void> { return (await loadScriptProviderV1(CARGO_WORKSPACE_PROVIDER_V1)).prepareInvocation(root, args, cwd, environment, control); }
let lockEnsurer: ((request: CargoLockEnsureRequestV1) => Promise<CargoLockOutcomeV1>) | undefined;
/** 🔒️ Registers the in-process implementation that brings a workspace lockfile up to date; the implementing module registers itself when it loads, so captured closures need no computed import. */
export function registerCargoLockEnsurerV1(ensurer: (request: CargoLockEnsureRequestV1) => Promise<CargoLockOutcomeV1>): void { lockEnsurer = ensurer; }
/** 🔏️ Brings the lockfile of the selected workspace up to date with its manifests before a locked Cargo command; a process whose repository layer is not loaded has nothing to refresh. */
export async function ensureCargoLockCurrentV1(request: CargoLockEnsureRequestV1): Promise<CargoLockOutcomeV1 | "absent"> { return lockEnsurer ? lockEnsurer(request) : "absent"; }

/** 🕸️ One Cargo invocation closed to the crates it selects: `arguments` names the generated manifest in any vector of the same selection (`undefined` when that vector must stay whole), `value`, `text` and `stream` bring what Cargo printed back to checkout paths. */
export type CargoClosedPlanningV1 = Readonly<{ notice: string; source(path: string): string | undefined; arguments(args: readonly string[]): string[] | undefined; text(text: string): string; value<T>(value: T): T; stream(source: NodeJS.ReadableStream): NodeJS.ReadableStream }>;
/** 🔭️ Names the invocation to close: the checkout root, the directory Cargo runs in, its compile arguments and environment. */
export type CargoClosePlanningRequestV1 = Readonly<{ root: string; cwd: string; args: readonly string[]; environment: Readonly<Record<string, string | undefined>>; signal?: AbortSignal }>;
let closePlanner: ((request: CargoClosePlanningRequestV1) => CargoClosedPlanningV1 | undefined) | undefined;
/** 🧰️ Registers the closed-workspace planner; the repository layer registers itself when it loads, so the planning of a build needs no import of it. */
export function registerCargoClosePlannerV1(planner: (request: CargoClosePlanningRequestV1) => CargoClosedPlanningV1 | undefined): void { closePlanner = planner; }
/** 🧩️ Closes the invocation to the path-dependency closure of its selection, or `undefined` when the whole workspace must run (no repository layer loaded, the selection is not closable, the lock is stale). */
const issuedClosingsV1 = new WeakMap<CargoClosedPlanningV1,Readonly<{root:string;cwd:string}>>();
export function closeCargoPlanningV1(request: CargoClosePlanningRequestV1): CargoClosedPlanningV1 | undefined { const closing=closePlanner?.(request); if(closing)issuedClosingsV1.set(closing,Object.freeze({root:resolve(request.root),cwd:resolve(request.cwd)})); return closing; }
/** 🔐️ Requires the actual issued closure of this checkout and invocation directory. */
export function requireCargoClosedPlanningV1(closing:CargoClosedPlanningV1,cwd:string):CargoClosedPlanningV1 { const issued=issuedClosingsV1.get(closing); if(!issued||issued.cwd!==resolve(cwd)||issued.root!==resolve(cwd))throw Error("Original Cargo closure for this invocation required"); return closing; }
