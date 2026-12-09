import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";

const rules=UNIT_CACHE_POLICY_V1.incremental;
/** 🌱️ Whether Cargo may keep incremental compilation sessions in a lane. */
export type LaneIncrementalModeV1=keyof typeof rules.values;
/** 🎯️ What a lane compiles for: `verify` (tests, checks, one-off builds) or `dev` (an interactive loop that edits and rebuilds the same crates). */
export type LanePurposeV1=keyof typeof rules.purposes;

/** 🎯️ The purpose of the lane of one Cargo subcommand: the policy names the subcommands of an interactive loop, every other subcommand (and none) verifies.
 * @see ../../🧬️schema/🔣️.json */
export function lanePurposeOfCargoV1(subcommand:string|undefined):LanePurposeV1{return(rules.subcommands as Readonly<Record<string,LanePurposeV1>>)[subcommand??""]??rules.defaultPurpose as LanePurposeV1;}

/** 🌱️ The incremental mode the policy sets for a purpose; verification lanes never keep incremental sessions. */
export function laneIncrementalModeV1(purpose:LanePurposeV1=rules.defaultPurpose as LanePurposeV1):LaneIncrementalModeV1{return(rules.purposes[purpose]??rules.default) as LaneIncrementalModeV1;}

/** 🧪️ The one environment entry that makes Cargo follow the mode, whatever the caller's environment or the profile says (the variable overrides both). */
export function laneIncrementalEnvironmentV1(purpose?:LanePurposeV1):Readonly<Record<string,string>>{return Object.freeze({[rules.variable]:rules.values[laneIncrementalModeV1(purpose)]});}
