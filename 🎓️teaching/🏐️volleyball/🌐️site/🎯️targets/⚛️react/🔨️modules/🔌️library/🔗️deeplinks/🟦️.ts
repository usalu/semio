/** 🔗️ Deep links into the simulator: the address that shows a rule's, lesson's or technique's scene in the stage.
 * @see ../../🗺️routing/🟦️.ts — the simulator address */
import { simulatorHash } from "../../🗺️routing/🟦️.ts";
import type { Discipline, RoleId, Rotation, Setup } from "../🟦️.ts";
import type { LessonState, Rule, RuleScene } from "../📚️catalogs/🟦️.ts";

const defaultRole = (discipline: Discipline): RoleId => (discipline === "beach" ? "P1" : "S");

/** 🎛️ A setup for a discipline with whatever a scene fixes: its role and its rotation. */
export function setupFor(discipline: Discipline, scene?: Pick<RuleScene, "role" | "rotation" | "phase">): Setup {
  const role = scene?.role;
  const named: RoleId | undefined = role === "blocker" ? "P1" : role === "defender" ? "P2" : role;
  const rotation = Math.min(discipline === "beach" ? 2 : 6, Math.max(1, scene?.rotation ?? 1)) as Rotation;
  return { discipline, net: null, role: named ?? defaultRole(discipline), rotation, serving: scene?.phase === "serve", bestOf: 1 };
}

const RULE_SCENES: Readonly<Record<Discipline, Readonly<Record<string, string>>>> = {
  indoor: { positions: "rotation", "rotation-order": "rotation", overlap: "overlap", "serving-team-free": "overlap", "service-order": "service" },
  beach: { "two-players": "rotation", "no-rotation": "rotation", "service-order": "service" },
};

/** 🔗️ The simulator hash for a rule scene the simulator can represent. */
export function sceneHash(discipline: Discipline, rule: Rule): string | null {
  const scene = rule.scene;
  if (scene === undefined || RULE_SCENES[discipline][rule.id] !== scene.kind || (scene.system !== undefined && scene.system !== (discipline === "indoor" ? "5-1" : "beach-2")) || (scene.phase !== undefined && scene.phase !== "serve" && scene.phase !== "receive")) return null;
  return simulatorHash({ setup: setupFor(discipline, scene), commands: [] });
}

/** 🔗️ The simulator hash that shows the state a lesson step points at: its rotation and role, serving in the serve phases. */
export function lessonHash(state: LessonState, fallbackRole?: RoleId): string {
  const discipline: Discipline = state.system === "beach-2" ? "beach" : "indoor";
  const setup = setupFor(discipline, { rotation: state.rotation, ...(state.role === undefined && fallbackRole === undefined ? {} : { role: (state.role ?? fallbackRole) as RoleId }) });
  return simulatorHash({ setup: { ...setup, serving: state.phase === "serve" }, commands: [] });
}
