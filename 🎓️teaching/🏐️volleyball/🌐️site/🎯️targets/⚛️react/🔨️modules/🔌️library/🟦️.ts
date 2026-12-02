/** 🔌️ The site's one port to `@teaching/volleyball`: the setup and decision vocabulary the pages speak, the URL codec of a decision and the typed functions the pages call. Pages import the library only through this module and its siblings, so the library's own names never leak into components.
 *
 * A decision is the `RallyChoices` of the rally module: who wins, how the serve was played, how well it was received, where the setter plays and how the first attack ends. The pages persist the decisions, the match replays them through `decide` (CQRS with event sourcing).
 *
 * @see ../../../../../📦️packages/🟦️typescript/🟦️.ts — the library
 * @see ../../../../../🧬️schema/🎬️match/🟦️.ts — the commands and events
 */
import { NET_HEIGHT_M, type AttackOutcome, type NetHeight, type ReceptionQuality, type RallyChoices, type ServeTechnique, type SetChoice, type Side } from "../../../../../🧬️schema/🎬️match/🟦️.ts";

export { NET_HEIGHT_M };
export type { AttackOutcome, NetHeight, ReceptionQuality, RallyChoices, ServeTechnique, SetChoice, Side };

/** 🏟️ Indoor or beach. */
export type Discipline = "indoor" | "beach";
/** 🪪️ A role of a system: the six indoor roles and the libero, or one of the two beach players. */
export type RoleId = "S" | "OPP" | "OH1" | "OH2" | "MB1" | "MB2" | "L" | "P1" | "P2";
/** 🔄️ A start rotation. */
export type Rotation = 1 | 2 | 3 | 4 | 5 | 6;
/** 🏁️ How many sets the match lasts at most (the reader practises with one). */
export type BestOf = 1 | 3 | 5;

/** 🎛️ What the reader sets up before a session: the discipline, the net (`null` until the reader has chosen the men's or the women's height: there is no default), the role, the start rotation, who serves first and how many sets are played. */
export type Setup = { readonly discipline: Discipline; readonly net: NetHeight | null; readonly role: RoleId; readonly rotation: Rotation; readonly serving: boolean; readonly bestOf: BestOf };

/** 🎛️ A setup whose net has been chosen: what a session needs. */
export type ChosenSetup = Setup & { readonly net: NetHeight };

/** ✅️ Whether the reader has chosen the net, so the setup can start a session. */
export const isChosen = (setup: Setup): setup is ChosenSetup => setup.net !== null;

/** 🎯️ The serve techniques of the catalog, in teaching order. */
export const SERVE_TECHNIQUES: readonly ServeTechnique[] = ["serve-underhand", "serve-float", "serve-jump-float", "serve-topspin", "serve-jump-topspin", "serve-sky-ball"];
/** 🎯️ The serve techniques each discipline plays. */
export const SERVES_OF: Readonly<Record<Discipline, readonly ServeTechnique[]>> = { indoor: ["serve-underhand", "serve-float", "serve-jump-float", "serve-topspin", "serve-jump-topspin"], beach: ["serve-underhand", "serve-float", "serve-topspin", "serve-sky-ball"] };
/** 🎯️ How well the serve is received. */
export const QUALITIES: readonly ReceptionQuality[] = ["perfect", "good", "poor"];
/** 🎯️ Where the setter plays the ball indoors. */
export const SET_CHOICES: readonly SetChoice[] = ["outside", "quick", "opposite", "pipe", "back-row"];
/** 🎯️ How the first attack of the rally ends. */
export const OUTCOMES: readonly AttackOutcome[] = ["ace", "serve-error", "kill", "blocked", "dug", "error"];

const SERVE_CODES: Readonly<Record<ServeTechnique, string>> = { "serve-underhand": "u", "serve-float": "f", "serve-jump-float": "j", "serve-topspin": "t", "serve-jump-topspin": "s", "serve-sky-ball": "k" };
const QUALITY_CODES: Readonly<Record<ReceptionQuality, string>> = { perfect: "p", good: "g", poor: "o" };
const SET_CODES: Readonly<Record<SetChoice, string>> = { outside: "o", quick: "q", opposite: "p", pipe: "i", "back-row": "b" };
const OUTCOME_CODES: Readonly<Record<AttackOutcome, string>> = { kill: "k", blocked: "b", dug: "d", error: "e", ace: "a", "serve-error": "s" };
const invert = <T extends string>(codes: Readonly<Record<T, string>>, code: string | undefined): T | undefined => (Object.keys(codes) as T[]).find((key) => codes[key] === code);

/** 🔗️ The compact URL form of a decision: `winner.serve.reception.set.outcome` with `u` or `t` (us, them) first and an empty part for a choice not made, e.g. `u.f.g.o.k`. */
export const CHOICES_CODEC = {
  encode(choices: RallyChoices): string {
    return [choices.winner === "us" ? "u" : "t", choices.serveTechnique === undefined ? "" : SERVE_CODES[choices.serveTechnique], choices.receptionQuality === undefined ? "" : QUALITY_CODES[choices.receptionQuality], choices.setChoice === undefined ? "" : SET_CODES[choices.setChoice], OUTCOME_CODES[choices.attackOutcome]].join(".");
  },
  decode(code: string): RallyChoices | null {
    const [who, serve, quality, set, outcome] = code.split(".");
    const attackOutcome = invert(OUTCOME_CODES, outcome);
    if ((who !== "u" && who !== "t") || attackOutcome === undefined) return null;
    const serveTechnique = invert(SERVE_CODES, serve);
    const receptionQuality = invert(QUALITY_CODES, quality);
    const setChoice = invert(SET_CODES, set);
    return { winner: who === "u" ? "us" : "them", ...(serveTechnique === undefined ? {} : { serveTechnique }), ...(receptionQuality === undefined ? {} : { receptionQuality }), ...(setChoice === undefined ? {} : { setChoice }), attackOutcome };
  },
} as const;

/** ✅️ Whether a value is a complete decision. */
export const isChoices = (value: unknown): value is RallyChoices => typeof value === "object" && value !== null && ((value as RallyChoices).winner === "us" || (value as RallyChoices).winner === "them") && OUTCOMES.includes((value as RallyChoices).attackOutcome);
