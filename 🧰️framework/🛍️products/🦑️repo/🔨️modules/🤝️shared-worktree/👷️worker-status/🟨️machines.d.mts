import type {FleetRegistryV1, MachineIssueV1} from "./🟨️consistency.mjs";
/** ⏲️ A value with the time it was observed. */
type Observed = Readonly<{atMs: number | null}>;
/** 🖥️ One fleet machine of `🧬️machines.json`. */
export type FleetMachineV1 = Readonly<{
  origin: string; fleetName: string; platform: string | null; host: string | null; fresh: boolean;
  declared: Readonly<{hardware: string | null; ipv4: string | null}> | null;
  identity: (Observed & Readonly<{names: Readonly<{computer: string | null; local: string | null; host: string | null}>; ipv4: readonly string[]; ipv6: readonly string[]; macs: readonly string[]; model: string | null; chip: string | null; rustdeskId: string | null}>) | null;
  issues: readonly MachineIssueV1[];
  power: (Observed & Readonly<{device: string; channel: number; label: string | null; on: boolean | null; watts: number | null; source: "binding" | "calibration"}>) | null;
  cpu: (Observed & Readonly<{busy: number | null; load: number | null; cores: number | null}>) | null;
  memory: (Observed & Readonly<{totalBytes: number | null; usedBytes: number | null; pressure: string | number | null}>) | null;
  disk: (Observed & Readonly<{freeBytes: number | null; totalBytes: number | null}>) | null;
  storage: (Observed & Readonly<{totalBytes: number | null; cacheBytes: number | null}>) | null;
}>;
/** 🔌️ One outlet of `🧬️machines.json`, bound to an origin or not. */
export type FleetOutletV1 = Observed & Readonly<{device: string; channel: number; label: string | null; on: boolean | null; watts: number | null; origin: string | null}>;
/** 🗂️ The overview of `🧬️machines.json`. */
export type FleetMachinesV1 = Readonly<{version: 1; observedAtMs: number; observer: string | null; partial: boolean; machines: readonly FleetMachineV1[]; outlets: readonly FleetOutletV1[]}>;
/** 🧰️ The readers the overview joins, replaceable by tests. */
export type FleetMachineReadersV1 = Readonly<{power: (input: any) => any; resources: (input: any) => any; storage: (input: any) => any; identity: (input: any) => any}>;
/** 🖥️ One row per fleet machine joined from the store, each reader within its budget. */
export function readMachinesV1(input: Readonly<{storeRoot: string; observer?: string | null; nowMs?: number; staleMs?: number; budgetMs?: number; registry?: FleetRegistryV1; bindings?: Readonly<Record<string, any>>; readers?: Partial<FleetMachineReadersV1>}>): Promise<FleetMachinesV1>;
