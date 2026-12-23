/** 🧩️ Authored component dependency row consumed by the runtime-closure resolver. */
export interface RuntimeComponentClosureRowV1 {
  readonly pluginId: string;
  readonly dependsOn?: readonly string[];
  readonly consumes?: readonly string[];
  readonly contributes?: readonly string[];
  readonly host?: unknown;
}

/** 🏠️ One closure root. `appScoped` marks a root booted as ONE of its crate's artifact apps, which
 * suppresses the host crate's "pull every component" edge (see `runtimeComponentClosure`). */
export type RuntimeComponentClosureRootV1 = string | { readonly id: string; readonly appScoped?: boolean };

/** 🕸️ Resolves a deterministic transitive runtime component closure. */
export function runtimeComponentClosure(components: readonly RuntimeComponentClosureRowV1[], roots: readonly RuntimeComponentClosureRootV1[]): string[];

/** 🤝️ The component a playground row boots, and the guests a hosted row adds to it. */
export function hostedPlaygroundOwnerV1(row: Readonly<Record<string, unknown>>, declaringPluginId: string): { readonly pluginId: string; readonly guests?: readonly string[] };

/** 🌱️ The closure roots of one playground row at boot or full scope. */
export function playgroundClosureRootsV1(row: Readonly<{ pluginId: string; app?: string; guests?: readonly string[] }>, scope?: "boot" | "full"): { readonly id: string; readonly appScoped: boolean }[];

/** 📥️ Source admission retains missing input facts separately from admitted closure membership. */
export type RuntimeInputAdmissionV1 = Readonly<{schemaVersion:1;status:"admitted";selected:readonly string[]}> | Readonly<{schemaVersion:1;status:"refused";missing:Readonly<{kind:"component"|"source";value:string}>}>;
export function runtimeInputAdmissionV1(components:readonly RuntimeComponentClosureRowV1[],roots:readonly RuntimeComponentClosureRootV1[],sourcePaths:readonly string[],sourceExists:(path:string)=>boolean):RuntimeInputAdmissionV1;
