/** 🧰️ Shared fixtures of the renderer tests: a twelve-player rally Timeline that exercises every field of the contract (clip changes with crossfade, a ball flight with Hermite keys and a contact, markers, arrows, guides) and the texts of the board.
 * @see ../../🧬️schema/🎬️timeline/🟦️.ts */
import type { PlayerKey, Timeline, Vec3 } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import type { Scene2dTexts } from "../../🔨️modules/🖼️scene2d/🟦️.ts";
import { loadFigure } from "../../🔨️modules/🧍️figures/🟦️.ts";
import { loadStaffage } from "../../🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";
import { PROP_ASSET_IDS, propSources, type Scene3dProps } from "../../🔨️modules/🧊️scene3d/🟦️.ts";

const v = (x: number, y: number, z: number): Vec3 => ({ x, y, z });
const ROLES = ["s", "opp", "oh1", "oh2", "mb1", "mb2"];
const HOME: [number, number][] = [[-6, 3], [-1.6, 3], [-1.6, 0], [-1.6, -3], [-6, -3], [-6, 0]];

const track = (id: string, team: "home" | "away", role: string, [x, z]: [number, number], sign: number, index: number) => {
  const facing = sign > 0 ? 0 : Math.PI;
  const keys: PlayerKey[] = [
    { timeS: 0, position: v(sign * x, 0, sign * z), facingRad: facing, clip: "idle-breathing", clipTimeS: 0.2 * index },
    { timeS: 1, position: v(sign * x, 0, sign * z), facingRad: facing, clip: "idle-breathing", clipTimeS: 1.2 * index + 1 },
    { timeS: 2, position: v(sign * (x + 1.2), 0, sign * (z - 0.8)), facingRad: facing + 0.4, clip: "dribble", clipTimeS: 0, blendS: 0.3 },
    { timeS: 3, position: v(sign * (x + 2), 0, sign * (z - 1)), facingRad: facing + 0.4, clip: "dribble", clipTimeS: 1 },
  ];
  return { id, team, role, number: index + 1, nameKey: `player.${id}`, keys };
};

/** 🎬️ Twelve players, a serve and a contact over three seconds. */
export function rallyFixture(discipline: "indoor" | "beach" = "indoor"): Timeline {
  const players = [
    ...HOME.map((p, i) => track(`h${i + 1}`, "home", ROLES[i]!, p, 1, i)),
    ...HOME.map((p, i) => track(`a${i + 1}`, "away", ROLES[i]!, p, -1, i)),
  ];
  return {
    schema: "semio.volleyball.timeline/v1", discipline, durationS: 3, players,
    ball: {
      keys: [
        { timeS: 0, position: v(-9, 2.2, 3), velocity: v(14, 4, -2), angularVelocity: v(0, 0, 40) },
        { timeS: 0.8, position: v(1.5, 3.4, 0.2), velocity: v(10, -6, -1), angularVelocity: v(0, 0, 40) },
        { timeS: 0.8, position: v(1.5, 3.4, 0.2), velocity: v(0, 6, 0), angularVelocity: v(5, 0, 30) },
        { timeS: 1.6, position: v(3, 3.4, 0), velocity: v(0, -6, 0), angularVelocity: v(5, 0, 30) },
        { timeS: 3, position: v(3, 0.105, 1), angularVelocity: v(0, 0, 0) },
      ],
    },
    markers: [{ id: "target", kind: "target", position: v(-6, 0, 0), playerId: "h6", labelKey: "marker.target", fromS: 0, toS: 2 }],
    arrows: [
      { id: "path-h6", kind: "movement", playerId: "h6", points: [v(-6, 0, 0), v(-5, 0, 0.5), v(-4, 0, 1)], labelKey: "arrow.path", fromS: 0, toS: 3 },
      { id: "preview", kind: "ball", points: [v(-9, 2.2, 3), v(-3, 4, 1.5), v(1.5, 3.4, 0.2)], labelKey: "arrow.ball" },
    ],
    guides: [{ id: "row-front", kind: "overlap-row", from: v(-1.6, 0, -4.5), to: v(-1.6, 0, 4.5), status: "ok", playerIds: ["h2", "h3", "h4"], labelKey: "guide.front" }, { id: "col-left", kind: "overlap-column", from: v(-9, 0, -3), to: v(0, 0, -3), status: "fault", labelKey: "guide.left" }],
    events: [{ timeS: 0, key: "caption.serve" }],
  };
}

/** 🌐️ English texts for the board tests. */
export const TEXTS: Scene2dTexts = {
  title: "Rotation 1, serve receive", description: "Twelve players on an indoor court, our side at the bottom.",
  role: (r) => r.toUpperCase(), player: (p) => `${p.team === "home" ? "Our" : "Their"} ${p.role.toUpperCase()}, number ${p.number ?? 0}${p.highlight === "selected" ? ", selected" : ""}`,
  zone: (z) => `Zone ${z}`, label: (k) => k, ball: (h) => `Ball, ${h.toFixed(1)} metres high`, net: "Net",
};

let props: Promise<Scene3dProps> | undefined;

/** 🏟️ The baked court, net and ball assets of the catalog as the renderer draws them (loaded once per run). */
export const propsFixture = (): Promise<Scene3dProps> => (props ??= (async () => {
  const assets = new Map((await loadStaffage(undefined, undefined, new Set(PROP_ASSET_IDS))).assets.map((a) => [a.id, a]));
  const src = propSources(assets);
  const [indoorCourt, beachCourt, net, indoorBall, beachBall] = await Promise.all([loadFigure(src.court.indoor), loadFigure(src.court.beach), loadFigure(src.net), loadFigure(src.ball.indoor), loadFigure(src.ball.beach)]);
  return { court: { indoor: indoorCourt, beach: beachCourt }, net, ball: { indoor: indoorBall, beach: beachBall } };
})());
