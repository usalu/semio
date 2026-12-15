/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry: any): void;
/** 🔑️ Identifies the complete authored graph implementation and policy authority. */
export function implementationRevision(): any;
/** 📋️ Lists the authored files of the implementation revision as workspace facts of the bytes they have right now; the taxonomy is a data input of the environment and is not listed. */
export function implementationRows(): any[];
/** 🧬️ Identifies current dependency resolution authority using only owned immutable source facts.
 * @param {string} workspaceRoot
 * @param {Record<string, { root: string }>} projects
 * @returns {string}
 */
export function dependencyResolutionAuthorityImplementation(workspaceRoot: string, projects: Record<string, {
    root: string;
}>): string;
/** 🏷️ Names this component as its roster entry does. */
export const component: "revision";
