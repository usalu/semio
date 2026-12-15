/** 🧮️ The part of a parsed Cargo manifest that one role depends on, in the shape the readers consume (so a reader of the projection gets the same answer as of the whole manifest); everything else (versions, features, registry dependencies, lints, metadata, order, comments) is not part of it. The pure function behind the `cargo-manifest` field row, shared by the inferring process and every judge.
 * @param {unknown} manifest
 * @param {string} role
 * @returns {import("../🟨️.d.mts").CargoManifestV1 & {workspace?: Readonly<{dependencies?: Readonly<Record<string, Readonly<{path?: string; package?: string}>>>}>}}
 * @see ./🧪️tests/🟦️.ts */
export function cargoManifestProjectionV1(manifest: unknown, role: string): import("../🟨️.d.mts").CargoManifestV1 & {
    workspace?: Readonly<{
        dependencies?: Readonly<Record<string, Readonly<{
            path?: string;
            package?: string;
        }>>>;
    }>;
};
/** 🏛️ Whether a parsed Cargo manifest declares a workspace: the only part of an ancestor manifest that decides where the walk to the workspace of a crate stops. */
export function cargoWorkspaceMarkerV1(manifest: any): {
    workspace: boolean;
} | {
    workspace?: undefined;
};
/** 🔖️ The aliases a crate inherits from its workspace (`alias = { workspace = true }` in its dependency tables, also per target), sorted and without repeats: the keys of the workspace dependency table it reads. */
export function cargoInheritedAliasesV1(manifest: any): any[];
/** 🧲️ What a workspace manifest says about the listed aliases, in the shape the dependency reader consumes: `{path, package?}` of a path dependency, `null` for an alias that is absent or has no path; every other alias, the members, the profiles, the versions and the order are not part of it, so an edit of another dependency of the workspace leaves a crate that does not inherit it as it was.
 * @param {unknown} manifest
 * @param {readonly string[]} aliases
 * @returns {Record<string, {path: string; package?: string} | null>} */
export function cargoWorkspaceDependenciesV1(manifest: unknown, aliases: readonly string[]): Record<string, {
    path: string;
    package?: string;
} | null>;
/** 📐️ The roles a Cargo manifest is read in, and what each role depends on: `graph` the path dependencies a crate compiles with (dev-dependencies only for `graph-tests`, the root of a test closure), `sources` the entry points and build script a crate compiles from (test, bench and example targets only for `sources-tests`). */
export const CARGO_MANIFEST_ROLES_V1: readonly string[];
