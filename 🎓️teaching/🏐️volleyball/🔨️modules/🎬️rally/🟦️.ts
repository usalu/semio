/** 🎬️ The rally module: schema-first commands and events, the event-sourced match state machine, the rally plan, the choreographer from plan to Timeline, and the local-first event log store.
 * @see ./🧭️match/🟦️.ts — state, `evolve`, scoring and projections
 * @see ./📜️decide/🟦️.ts — `decide`
 * @see ./🗺️plan/🟦️.ts — `planRally`
 * @see ./🎭️choreograph/🟦️.ts — `choreograph`
 * @see ./💾️store/🟦️.ts — the log store
 * @see ../../🧬️schema/🎬️match/🔣️.json — the contract */
export { INITIAL_STATE, advance, commandsOf, evolve, isDeciding, other, pointBodies, project, projectPlayerView, rolesOnCourt, rotationsOf, rulesOf, scoreOf, serverRole, servingPlayer, setServer, setTarget, teamOf, zonesOf } from "./🧭️match/🟦️.ts";
export type { Body, MatchState, SetRules } from "./🧭️match/🟦️.ts";
export { apply, decide } from "./📜️decide/🟦️.ts";
export { FLIGHT_DT, LEAD_IN_S, NET_CLEARANCE_M, blockSlots, courtOf, envOf, inBounds, linesOf, planRally, realise, resolveChoices, rngOf, slots, toWorld, yawTo, yawWorld } from "./🗺️plan/🟦️.ts";
export type { Realised } from "./🗺️plan/🟦️.ts";
export { choreograph, choreographDetailed } from "./🎭️choreograph/🟦️.ts";
export type { ChoreographyControl, Diagnostics } from "./🎭️choreograph/🟦️.ts";
export { LIMITS, Mover, Path, minTime, profile, roundedPath } from "./🏃️motion/🟦️.ts";
export type { Limits, Profile } from "./🏃️motion/🟦️.ts";
export { ALIASES, DERIVED, LATERAL_MIN_M, RECOVER_S, TECHNIQUES, contactAnchor, contactAt, contactFromPosition, contractOf, courtFor, holdAt, mirrorable, nominalLaunch, offsetOf, playedBy, playedS, positionAt, reachOf, rootFor, technique, travelAt } from "./📋️clips/🟦️.ts";
export type { ClipContract, Played } from "./📋️clips/🟦️.ts";
export { createMatchStore, decodeHash, encodeHash, localLogStorage, memoryLogStorage } from "./💾️store/🟦️.ts";
export type { KeyValueStorage, LogStorage, MatchStore } from "./💾️store/🟦️.ts";
