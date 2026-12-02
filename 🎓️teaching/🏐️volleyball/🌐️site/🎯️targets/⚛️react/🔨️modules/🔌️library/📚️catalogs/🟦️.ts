/** 📚️ The catalogs the pages read, loaded on demand so no page pays for another's data: rules, techniques, lessons, systems and glossary, each bilingual and handcrafted in the library's catalog.
 *
 * @see ../../../../../../../🗂️catalog — the catalog JSON the library validates against its schemas
 */
import type { Text } from "../../🌐️i18n/🟦️.ts";
import type { Discipline, RoleId } from "../🟦️.ts";

/** 🎬️ The stage a rule is shown on: what to draw and where. */
export type RuleScene = { readonly kind: string; readonly system?: "5-1" | "beach-2"; readonly rotation?: number; readonly phase?: string; readonly role?: RoleId | "blocker" | "defender" };
/** 📜️ One rule. */
export type Rule = { readonly id: string; readonly title: Text; readonly explanation: Text; readonly rule: string; readonly scene?: RuleScene };
/** 📖️ A section of the rulebook. */
export type RuleSection = { readonly id: string; readonly title: Text; readonly rules: readonly Rule[] };
/** 📘️ The rulebook of a discipline. */
export type Rulebook = { readonly discipline: Discipline; readonly edition: Text; readonly sections: readonly RuleSection[] };

/** 🎯️ A numeric range with its basis. */
export type Range = { readonly min: number; readonly max: number; readonly basis: "literature" | "authored-estimate" };
/** 🎯️ The families of technique. */
export type Family = "serve" | "pass" | "set" | "attack" | "block" | "defense";
/** 🎯️ One technique of the catalog. */
export type Technique = {
  readonly id: string;
  readonly title: Text;
  readonly summary: Text;
  readonly discipline: readonly Discipline[];
  readonly family: Family;
  readonly contact: string;
  readonly clip: string;
  readonly cues: readonly Text[];
  readonly launch: { readonly speed: Range; readonly angle: Range; readonly spin: { readonly kind: "topspin" | "backspin" | "sidespin" | "none"; readonly rate: Range; readonly axis: readonly [number, number, number] } };
  readonly contactHeight: Range;
};

/** 🔠️ The families in teaching order. */
export const FAMILIES: readonly Family[] = ["serve", "pass", "set", "attack", "block", "defense"];

/** 📜️ The rulebook of a discipline. */
export async function loadRulebook(discipline: Discipline): Promise<Rulebook> {
  const book = discipline === "indoor" ? await import("../../../../../../🗂️catalog/📜️rules/indoor/🔣️.json") : await import("../../../../../../🗂️catalog/📜️rules/beach/🔣️.json");
  const data = book.default as unknown as { readonly edition: Text; readonly sections: readonly RuleSection[] };
  return { discipline, edition: data.edition, sections: data.sections };
}

/** 🎯️ Every technique of the catalog. */
export async function loadTechniques(): Promise<readonly Technique[]> {
  const catalog = await import("../../../../../../🗂️catalog/🎯️techniques/🔣️.json");
  return (catalog.default as unknown as { readonly techniques: readonly Technique[] }).techniques;
}

/** 📍️ A point on our half: `x` metres from the net towards our baseline (negative), `z` metres to the right of a player facing the net. */
export type Point = { readonly x: number; readonly z: number };
/** 🎽️ What a role does. */
export type RoleKind = "setter" | "opposite" | "outside" | "middle" | "libero" | "player";
/** 🪪️ A role of a system. */
export type SystemRole = { readonly id: RoleId; readonly kind: RoleKind; readonly name: Text; readonly job?: Text };
/** 🧩️ One foot position per role; a role that is off the court has none. */
export type Formation = Readonly<Partial<Record<RoleId, Point>>>;
/** 🔄️ One rotation of a system: who stands in which zone, where everyone stands at the serve-receive and at our serve, and why. */
export type SystemRotation = {
  readonly id: number;
  readonly name: string;
  readonly lineup?: Readonly<Record<"1" | "2" | "3" | "4" | "5" | "6", RoleId>>;
  readonly receive: Formation;
  readonly serve: Formation;
  readonly why: { readonly receive: Readonly<Partial<Record<RoleId, Text>>>; readonly serve: Readonly<Partial<Record<RoleId, Text>>> };
};
/** 🏐️ A rotation system: its roles and its rotations. */
export type System = {
  readonly id: "5-1" | "beach-2";
  readonly discipline: Discipline;
  readonly title: Text;
  readonly summary: Text;
  readonly roles: readonly SystemRole[];
  readonly zoneOrder?: readonly RoleId[];
  readonly rotations: readonly SystemRotation[];
};

/** 🔄️ The rotation system of a discipline. */
export async function loadSystem(discipline: Discipline): Promise<System> {
  const file = discipline === "indoor" ? await import("../../../../../../🗂️catalog/🔄️systems/5-1/🔣️.json") : await import("../../../../../../🗂️catalog/🔄️systems/beach-2/🔣️.json");
  return (file.default as unknown as { readonly system: System }).system;
}

/** 🏟️ The dimensions of a court in metres. */
export const COURTS = { indoor: { lengthM: 18, widthM: 9, freeM: 3, attackLineM: 3 }, beach: { lengthM: 16, widthM: 8, freeM: 3, attackLineM: 0 } } as const;

/** 🧭️ The simulator state a lesson step points at. */
export type LessonState = { readonly system: "5-1" | "beach-2"; readonly rotation: number; readonly phase: "receive" | "serve" | "base-defense" | "attack" | "transition"; readonly role?: RoleId };
/** 🪜️ One step of a lesson. */
export type LessonStep = { readonly id: string; readonly title: Text; readonly text: Text; readonly state: LessonState };
/** 📋️ What a role is responsible for in one phase. */
export type Responsibility = { readonly phase: LessonState["phase"]; readonly items: readonly Text[]; readonly state: LessonState };
/** 📚️ A lesson: from one role's point of view, a concept or beach. */
export type Lesson = { readonly id: string; readonly kind: "role" | "beach" | "concept"; readonly system: "5-1" | "beach-2"; readonly role?: RoleId; readonly title: Text; readonly summary: Text; readonly steps: readonly LessonStep[]; readonly responsibilities?: readonly Responsibility[]; readonly mistakes?: readonly Text[] };
/** 📖️ A glossary term. */
export type Term = { readonly id: string; readonly term: Text; readonly definition: Text };

/** 📚️ The lessons and the glossary. */
export async function loadLessons(): Promise<{ readonly lessons: readonly Lesson[]; readonly glossary: readonly Term[] }> {
  const catalog = await import("../../../../../../🗂️catalog/📚️lessons/🔣️.json");
  return catalog.default as unknown as { readonly lessons: readonly Lesson[]; readonly glossary: readonly Term[] };
}
