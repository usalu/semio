/** 🔬️ How a binding was established: declared by a human or proven by a pulse of load on one worker. */
export type FleetPlugEvidenceV1 = Readonly<{method: "declared" | "pulse"; atMs: number; deltaWatts?: number; secondDeltaWatts?: number}>;
/** 🔌️ One declared binding of an origin to a Shelly outlet. */
export type FleetPlugV1 = Readonly<{device: string; switch: number; label: string; evidence?: FleetPlugEvidenceV1}>;
/** 🔌️ The declared bindings of `🧬️plugs.json`. */
export type FleetPlugBindingsV1 = Readonly<{version: 1; plugs: Readonly<Record<string, FleetPlugV1>>}>;
/** 👁️ One observer snapshot of the store. */
export type FleetPowerObserverV1 = Readonly<{origin: string; atMs: number; fresh: boolean}>;
/** 🔋️ One outlet with its freshest reading. */
export type FleetPowerOutletV1 = Readonly<{device: string; channel: number; label: string | null; host: string | null; on: boolean; watts: number; atMs: number; observer: string; origin: string | null}>;
/** 🖥️ The outlet of one machine. */
export type FleetPowerMachineV1 = Readonly<{device: string; channel: number; label: string | null; on: boolean; watts: number; atMs: number; source: "binding" | "calibration"}>;
/** 📊️ The projection of `🧬️power.json`. */
export type FleetPowerV1 = Readonly<{version: 1; observedAtMs: number; observers: readonly FleetPowerObserverV1[]; outlets: readonly FleetPowerOutletV1[]; machines: Readonly<Record<string, FleetPowerMachineV1>>}>;

/** 🔌️ The declared origin to outlet bindings, validated by hand. */
export function readPlugBindingsV1(file?: string): FleetPlugBindingsV1;
/** 📊️ The power per outlet and per origin from the fleet store, read only. */
export function readFleetPowerV1(input: Readonly<{storeRoot: string; nowMs?: number; staleMs?: number; plugs?: string}>): FleetPowerV1;
