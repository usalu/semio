import type {ViteRuntimeChannelV1} from "@semio-tech/repo-lib/dev";

/** 🧩️ One watched component; `installDirectory` overrides `<installRoot>/<directoryName>` when a host serves extensions from several activation lanes. */
export type ActivationComponentSpec = Readonly<{ pluginId: string; directoryName: string; role: "plugin" | "extension"; sourceRoot: string; installDirectory?: string; cratePath?: string }>;

/** 🪪️ The private serve instance a dev server runs in: lazily built components are staged from the shared build output into its own module root and receipt. */
export type ActivationInstanceSpec = Readonly<{ variant: string; profile: "prototype" | "release"; activation: string; modules: string; sourceModuleRoot: string }>;

/** ⚙️ Where the activation plugin observes receipts, which modules it serves and which components it watches. */
export type ActivationVitePluginOptions = { readonly cutDemand?: ViteRuntimeChannelV1; readonly cutChannel?: ViteRuntimeChannelV1; readonly cutDigest?: string; readonly cutSourceRoot?: string; readonly replaySourceRoot?: string; readonly prefetchMissingComponents?: boolean; readonly instance?: ActivationInstanceSpec; readonly receiptDirectory: string; readonly sharedReceiptDirectory?: string; readonly supportFontRoot?: string; readonly playRoot?: string; readonly extensionGate?: ReturnType<typeof import("../🛡️extension-route/🟦️.ts").createExtensionPublicationGateV1>; readonly moduleRoot: string; readonly installRoot: string; readonly freshnessRoot?: string; readonly components: readonly ActivationComponentSpec[] };
