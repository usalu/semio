import type { FrameworkOsBootExecution, FrameworkOsBootOptions, ShellHostPortsV1 } from "@semio-tech/framework-renderer-react";

/** 📨️ Inputs shared by the selected renderer entries. */
export type RendererBootInputV1 = Pick<FrameworkOsBootOptions, "plugins" | "appId" | "appRole" | "locks" | "defaults" | "brand" | "siteNavigation"> & {
  readonly options: {
    readonly backboneWorkerFactory?: FrameworkOsBootExecution["backboneWorkerFactory"];
    readonly documentServices?: FrameworkOsBootExecution["documentServices"];
    readonly formatCatalog?: ShellHostPortsV1["formatCatalog"];
    readonly samples?: ShellHostPortsV1["samples"];
    readonly product?: ShellHostPortsV1["product"];
    readonly exactSolidWorkerFactory?: ShellHostPortsV1["exactSolidWorkerFactory"];
    readonly surfaceSessionFactories?: FrameworkOsBootOptions["surfaceSessionFactories"];
  };
  readonly rows: FrameworkOsBootOptions["catalog"];
  readonly plugin: string;
};
