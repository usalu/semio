/** 🩺️ Findings carried by bundled documents and their on-demand validator. */
import type { Asset, Issue } from "@teaching/staffage";

export const verdicts = new WeakMap<Asset, readonly Issue[] | string>();
type Validator = typeof import("../🔬️validation/🟦️.ts");
let validator: Validator | undefined;
let validatorRequest: Promise<Validator> | undefined;
export const loadValidator = (): Promise<Validator> => validatorRequest ??= import("../🔬️validation/🟦️.ts").then((loaded) => validator = loaded, (error: unknown) => { validatorRequest = undefined; throw error; });

export const currentValidator = (): Validator | undefined => validator;
