/** 🗣️ One issue of `🧬️machines.json`. */
export type MachineIssueV1 = Readonly<{key: "host-name-mismatch" | "outlet-name-mismatch" | "outlet-unverified" | "ip-mismatch" | "duplicate-host-name" | "rustdesk-missing" | "identity-missing" | "identity-stale"; en: string; de: string; fix: string | null}>;
/** 🧾️ The declared registry of `🧬️fleet.json`. */
export type FleetRegistryV1 = Readonly<{version: 1; machines: Readonly<Record<string, Readonly<{name: string; hardware: string | null; plug: string | null; ipv4: string | null}>>>}>;
/** 🧾️ Reads the declared registry. */
export function readFleetRegistryV1(file?: string): FleetRegistryV1;
/** 🗣️ Builds one issue. */
export function machineIssueV1(key: MachineIssueV1["key"], values?: Readonly<Record<string, string | number>>, fix?: string | null): MachineIssueV1;
/** 🛠️ The host name fix command of a platform. */
export function hostNameFixV1(platform: string | null, name: string): string | null;
/** 🛠️ The outlet name fix command. */
export function outletNameFixV1(host: string | null, channel: number, name: string): string | null;
/** 👯️ Origins sharing an operating system name label. */
export function duplicateHostNamesV1(observed: Readonly<Record<string, readonly string[]>>): Readonly<Record<string, Readonly<{label: string; others: readonly string[]}>>>;
/** 🔎️ The issues of one machine. */
export function machineIssuesV1(input: Readonly<{origin: string; platform: string | null; declared: FleetRegistryV1["machines"][string] | undefined; identity: any | null; host: string | null; addresses: readonly string[]; outlet: Readonly<{label: string | null; host: string | null; channel: number; verified: boolean}> | null; duplicate?: Readonly<{label: string; others: readonly string[]}>; nowMs: number; staleMs?: number}>): readonly MachineIssueV1[];
