/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry: any): void;
/** 🗺️ Flattens every plugin playground row from Cargo manifests (with authored `distDir`).
 * @param {readonly string[]} configFiles
 * @param {string} workspaceRoot
 * @param {readonly import("../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts").CatalogBuildContributionV1[]} [catalogContributions]
 */
export function collectPlaygroundCatalog(configFiles: readonly string[], workspaceRoot: string, catalogContributions?: readonly import("../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts").CatalogBuildContributionV1[]): any[];
/** 🌐️ Per-component `build` / `build-<variant>-site` targets that publish CDN trees: each variant runs the distribution build of its
 * playground row declared on the component crate, and `build` is the union of them.
 * @see ../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts */
export function pluginSiteTargetsForCrate(root: any, allPlaygrounds: any, stagingProjectRoot: any, workspaceRoot: any): {};
/** 🏞️ Constructs admitted site targets only through their physical canonical release producer. */
export function playgroundSiteTargetsForAdmissionV1(root: any, playgrounds: any, workspaceRoot: any, registry: any, selectedTargets: any): {};
/** 🏗️ Gives each Cargo-declared playground session an independent generated artifact: a pure function of the committed
 * semantic descriptors of its runtime closure, so no session waits on a component build.
 * @returns {import("../🟨️.d.mts").GeneratedProjectV1["targets"]} */
export function playgroundSessionTargets(configFiles: any, workspaceRoot: any, catalogContributions?: any[]): import("../🟨️.d.mts").GeneratedProjectV1["targets"];
/** 📊️ How often the component scan ran and how often a recorded one answered, for the tests that pin the sharing.
 * @returns {{computed:number,reused:number,kept:number}} */
export function playgroundComponentScanCountsV1(): {
    computed: number;
    reused: number;
    kept: number;
};
/** 🔑️ Names a catalog by its workspace, its manifests and its build contributions, so another catalog never shares a scan. */
export function playgroundCatalogDigestV1(configFiles: any, workspaceRoot: any, catalogContributions: any): string;
/** 🔭️ Scans the catalog once per digest: a later call replays the observations the scan was made from into the observation it runs in, and scans again only when one of them moved. Every call gets its own maps. */
export function playgroundComponentScanV1(configFiles: any, workspaceRoot: any, catalogContributions: any, heartbeat: any): Promise<{
    components: Map<any, any>;
    playgrounds: any[];
    projectOwners: Map<any, any>;
}>;
/** 🧵️ Declares completed runtime prerequisites, cacheable validation and profile-specific browser producers.
 * A lane's preparation is a cached verdict over the `component` targets of its closure (each replays from its own receipt), so no lane compiles; its
 * activation owns a restorable runtime directory and hashes the owner trees of the components it records. The production Vite bundle replays from the
 * receipt of its store output over the `viteBundleSources` contract (the framework and os-dev trees, the lane's owner roots and development contribution). */
/** 🎯️ Generated Nx targets for every playground preparation, activation, install and serve command.
 * @param {readonly string[]} configFiles
 * @param {string} workspaceRoot
 * @param {string} projectRoot
 * @returns {Record<string, { cache: boolean, continuous?: boolean, dependsOn: string[], outputs: string[], inputs?: unknown[], metadata?: { semio?: { orchestrator?: boolean, execution?: object, runtimeInputAdmission?: object } }, options: { command: string, forwardAllArgs?: boolean } }>}
 * 🏠️ Boot closure: host sessions must serve before the full catalog materializes. `appScoped: true` keeps the host's own depends-on/consumes without the host-fanout that otherwise selects every crate.
 * ⚡ `serve` must not wait on activate: warm `served` boots from already-staged modules (content-hash freshness inside ServeScript) in seconds. `dev` still depends on boot-only activate so the host is materialized before Vite, then the activation Vite plugin prefetches the rest on demand.
 * 🌐️ `S_HUB_URL` and `S_DATA_DIR` are baked into the bundle at Vite `define` time (`🏗️builder/🌐️vite/🟦️.ts:237`, `import.meta.env.VITE_S_HUB_URL`), so two bundles that differ only by which hub they sign in against are DIFFERENT artifacts. Without these env inputs the cache key ignores them and a cached bundle silently answers for the wrong hub.
 */
export function playgroundPreparationTargets(configFiles: readonly string[], workspaceRoot: string, projectRoot: string, contracts: {}, catalogContributions: any[], context: any, selectedTargets: any): Record<string, {
    cache: boolean;
    continuous?: boolean;
    dependsOn: string[];
    outputs: string[];
    inputs?: unknown[];
    metadata?: {
        semio?: {
            orchestrator?: boolean;
            execution?: object;
            runtimeInputAdmission?: object;
        };
    };
    options: {
        command: string;
        forwardAllArgs?: boolean;
    };
}>;
/** 🏷️ Names this component as its roster entry does. */
export const component: "playground-targets";
