import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🛤️ A lane of the edit health policy.
 * @see ../🧬️schema/🔣️.json */
export type EditLaneV1=keyof typeof schema.definitions.Policy.const["lanes"];
/** 🎯️ The files and folders (checkout-relative, `/` separated) of one lane that a command is proven to read. */
export type EditHealthReachV1=Readonly<{files:readonly string[];directories:readonly string[];above?:boolean}>;
/** 🎯️ The proof an exact command hands to the wait: which lanes it covers and what it reads in them; a lane without a row, or no scope at all, always waits. A leaf of its own so that a module which only names the proof does not carry the edit health runtime (and everything its adapters reach) in its import closure.
 * @see ../🧬️schema/🔣️.json */
export type EditHealthScopeV1=Readonly<{version:1;proof:"named-tests"|"named-tests-widened"|"cargo-packages"|"cargo-workspace-lock"|"typescript-only";lanes:Readonly<Partial<Record<EditLaneV1,EditHealthReachV1>>>}>;
