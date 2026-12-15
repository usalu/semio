/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry: any): void;
/** 🗂️ Resolves the cache class the workspace policy declares for one target name: a row that names the name exactly decides first, then the first row with a matching head, tail or token; a name no row classifies has none and never replays.
 * @see ../../../../⚡️caching/🧬️schema/🔣️.json */
export function targetClassV1(name: any, rows?: any): any;
/** 🛡️ Whether one explicit input of a target (a file or glob it names itself, neither a named input nor a dependency group nor a negation) selects a path the exclusions remove: such a target reads that path on purpose, so the exclusions would hide a real read from its key.
 * @see ../../../../🏗️build/🔣️policy.json */
export function excludedInputConflictV1(inputs: any, namedInputs: any, patterns: any, matches: any, projectRoot: any): any;
/** 💾️ Admits one cache decision against the closed schema once and shares the frozen record between every target that carries it.
 * @see ../../../../🏗️build/🏃️execution/🧬️schema/💾️cache.json */
export function cacheDecisionV1(decisionClass: any, reason: any, identity: any): any;
/** 🔖️ Records why a target replays or always executes next to its execution contract. */
export function withCacheDecision(target: any, decisionClass: any, reason: any): any;
/** 🧭️ Names the physical fact behind a workspace-policy refusal to replay. */
export function uncachedDecisionV1(name: any): string[];
/** 🛡️ Side effects and live processes cannot be replayed as completed task results, and neither can a target nothing classifies: a target replays only when the owner declared it deterministic, the policy classes its name as deterministic or its command verifies. */
export function targetPolicy(name: any, target: any, policy: any, identity: any): any;
/** 🚧️ A replayed producer must declare what it writes: a target classed `pure-function-of-inputs` that declares no output (and is neither a Rust build intent, a host-platform output declaration nor a pure ordering task) would replay as an empty success on a clean checkout, so it stops being replayable instead. */
export function cachedOutputsAdmittedV1(target: any): any;
/** ⚖️ Admits the work a target declares for the host scheduler (`metadata.semio.work`, schema `⚖️work.json`): the declared class, or `undefined` when the target declares nothing; a declaration the schema refuses fails the inference of the owner.
 * @see ../../../🏃️execution/🧬️schema/⚖️work.json */
export function targetWorkClassV1(target: any, identity: any): any;
/** 🏃️ Admits one declared source or native command owner against its closed production contract. */
export function targetExecutionKindV1(target: any, identity: any): any;
/** 🎯️ Declares the execution service owned by one generated command factory. */
export function executionTargetV1(kind: any, target: any, scope: any): any;
/**
 * 🎚️ Applies the workspace target convention: every target runs through
 * {@link DEFAULT_EXECUTOR}, and a project that owns a `📜️script.ts` runs from
 * its own root, so a `📋️project.json` only spells out what actually differs.
 * Projects without one keep the workspace-root default and thereby delegate to
 * the root `📜️script.ts`.
 * @param {Record<string, any>} target
 * @param {string} root
 * @param {boolean} ownsScript
 */
export function targetWithDefaults(target: Record<string, any>, root: string, ownsScript: boolean): {
    executor: any;
} | {
    executor: any;
    options: any;
};
/** 🛠️ Exposes the pinned wasm toolchain (wasm-pack, wasm-bindgen and the immutable Binaryen optimizer preparation) as a target dependency before compiler execution. */
export function withWasmTooling(targets: any, required: any): any;
/** 🏷️ Names this component as its roster entry does. */
export const component: "target-policy";
export function matchesUncached(name: any, policy: any): any;
export function mutatingName(name: any): boolean;
export function liveName(name: any): boolean;
export function verifyCommand(target: any): boolean;
export function normalizedTargetName(name: any): any;
export function targetExclusionsV1(name: any, rows?: any): any;
export function cacheableFamily(name: any, rows: any): boolean;
