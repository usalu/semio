/** 🧍️ A formation of the catalog as figures of the board, each with the sentence a screen reader says.
 * @see ../🟦️.tsx — the board */
import type { Translate } from "../../🌐️i18n/🟦️.ts";
import { formatLength, type Language } from "../../🌐️i18n/🟦️.ts";
import type { Formation, System } from "../../🔌️library/📚️catalogs/🟦️.ts";
import type { RoleId } from "../../🔌️library/🟦️.ts";
import type { Units } from "../../💾️persistence/🟦️.ts";
import type { BoardPlayer } from "../🟦️.tsx";

/** 🧍️ The figures of a formation; `self` is the reader's role. */
export function formationPlayers(system: System, formation: Formation, self: RoleId | null, language: Language, units: Units, t: Translate): BoardPlayer[] {
  return (Object.entries(formation) as [RoleId, { x: number; z: number }][]).map(([role, point]) => {
    const name = system.roles.find((candidate) => candidate.id === role)?.name[language] ?? role;
    const depth = formatLength(Math.abs(point.x), units, language);
    const side = formatLength(Math.abs(point.z), units, language);
    const lateral = point.z === 0 ? t("board.centre") : point.z > 0 ? t("board.right", { distance: side }) : t("board.left", { distance: side });
    return { id: role, label: role, x: point.x, z: point.z, team: "home" as const, selected: role === self, description: t("board.position", { role: name, depth, lateral }) };
  });
}
