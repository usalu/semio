import type { MountedUiActionOrigin, UiIntentEvent } from "./🗑️generated/mounted-wit-types-1218/interfaces/semio-framework-events.js";

type Same<A, B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
type Assert<T extends true> = T;

export type MountedIntentAssertions = [
  Assert<Same<MountedUiActionOrigin, {activationGeneration: bigint; actionSequence: bigint}>>,
  Assert<Same<UiIntentEvent["origin"], MountedUiActionOrigin | undefined>>,
  Assert<Omit<UiIntentEvent, "origin"> extends UiIntentEvent ? true : false>,
];
