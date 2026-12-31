/** 🍂️ The season transform against an independent rank, numpy, shapely and python-jsonschema (🐍️.py) on the lavender season.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🍂️season/🔣️.json — the vectors
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Material, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import type { Season, SeasonDocument } from "../../🧬️schema/🍂️season/🟦️.ts";
import { fallbackIn, holdsSolid, kinOf, organsOf, seasonedAsset, seasonedRendition, ranksOf, redyedIn, standInLook, standingFor } from "../../🔨️modules/🍂️season/🟦️.ts";
import { LEAFY_KINDS, Palette, appearancesOf, courseAt, heirsOf } from "../../🔨️modules/🍂️season/🎚️state/🟦️.ts";
import { axisOf, girthed, measureOf, resized } from "../../🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { attachmentsOf, detached } from "../../🔨️modules/🍂️season/🧲️attachment/🟦️.ts";
import { Stack, sceneIn } from "../../🔨️modules/🍂️season/🔭️standing/🟦️.ts";
import { bearersOf, bladeWidth, mostWorn, onPlane, scaled, surfaceOf } from "../../🔨️modules/🍂️season/✏️drawing/🟦️.ts";
import { SEASON_WORDS, greyIssues, seasonIssues, seasonValidator, styleIssues, outlivedIssues, renditionsOf } from "../../🔨️modules/🍂️season/🩺️check/🟦️.ts";
import { outliving, stemGaps, thinPens } from "../../🔨️modules/🍂️season/🩺️check/🎭️rendition/🟦️.ts";
import { LACED_SHARE, hiddenShare, meanWidth } from "../../🔨️modules/🎨️depiction/🖌️paint/🟦️.ts";
import { visibleRuns } from "../../🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { copyMesh } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fx = read("../../🧫️fixtures/🍂️season/🔣️.json");
const document = read(`../../🧫️fixtures/🍂️season/${fx.season}`) as SeasonDocument;
const season: Season = document.season;
const asset = read(`../../🗂️catalog/🌳️vegetation/${season.asset}/🔣️.json`).asset as Asset;
const QUALITY = { chordM: 0.005, minSegments: 8, maxSegments: 64 };
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;
const AXES = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
const stateOf = (stage: string) => ({ ...fx.stages.state, stage });

function hull(points: readonly (readonly [number, number])[]): { bounds: number[]; area: number } {
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list: readonly (readonly [number, number])[]): (readonly [number, number])[] => {
    const out: (readonly [number, number])[] = [];
    for (const p of list) {
      while (out.length > 1) {
        const [a, b] = [out[out.length - 2]!, out[out.length - 1]!];
        if ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 1e-12) break;
        out.pop();
      }
      out.push(p);
    }
    return out.slice(0, -1);
  };
  const ring = [...half(sorted), ...half([...sorted].reverse())];
  const area = ring.reduce((sum, p, i) => sum + p[0] * ring[(i + 1) % ring.length]![1] - ring[(i + 1) % ring.length]![0] * p[1], 0) / 2;
  const [xs, ys] = [points.map((p) => p[0]), points.map((p) => p[1])];
  return { bounds: [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)].map(round), area: round(area) };
}

const rotated = ([x, y, z, w]: readonly number[], p: readonly number[]): number[] => {
  const t = [2 * (y! * p[2]! - z! * p[1]!), 2 * (z! * p[0]! - x! * p[2]!), 2 * (x! * p[1]! - y! * p[0]!)];
  return [p[0]! + w! * t[0]! + y! * t[2]! - z! * t[1]!, p[1]! + w! * t[1]! + z! * t[0]! - x! * t[2]!, p[2]! + w! * t[2]! + x! * t[1]! - y! * t[0]!];
};

function vertices(solid: VolumeSolid): number[][] {
  if (solid.kind !== "polyhedron") {
    const { positions } = copyMesh(solid, QUALITY);
    return Array.from({ length: positions.length / 3 }, (_, i) => [positions[3 * i]!, positions[3 * i + 1]!, positions[3 * i + 2]!]);
  }
  const { translation = [0, 0, 0], rotation = [0, 0, 0, 1], scale = [1, 1, 1] } = solid.transform ?? {};
  return solid.vertices.map((v) => rotated(rotation, [v[0] * scale[0]!, v[1] * scale[1]!, v[2] * scale[2]!]).map((x, d) => x + translation[d]!));
}

const views = (points: readonly number[][]) => Object.fromEntries(Object.entries(AXES).map(([view, [a, b]]) => [view, hull(points.map((p) => [p[a]!, p[b]!] as const))]));

function copiesOf(solid: VolumeSolid): number[][] {
  const points = vertices(solid);
  const repeat = solid.repeat;
  if (repeat === undefined) return points;
  const { translation = [0, 0, 0], rotationRad = 0, origin = [0, 0, 0] } = repeat;
  const [c, s] = [Math.cos(rotationRad), Math.sin(rotationRad)];
  const all: number[][] = [];
  let now = points;
  for (let k = 0; k < repeat.count; k++) {
    all.push(...now);
    now = now.map((p) => {
      const [v, w] = [p[1]! - origin[1]!, p[2]! - origin[2]!];
      return [p[0]! + translation[0]!, c * v - s * w + origin[1]! + translation[1]!, s * v + c * w + origin[2]! + translation[2]!];
    });
  }
  return all;
}

const agree = (projection: unknown, expected: unknown): { projection: unknown } => {
  assert.deepEqual(projection, expected);
  return { projection };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    layers: {
      subject: () => {
        const flat: Asset = { ...asset, rig: { ...asset.rig, root: "b", bones: [{ id: "b", parent: null, title: { en: "b", de: "b" }, x: 0, y: 0, angleDeg: 0, lengthM: 1, joint: asset.rig.bones[0]!.joint }] } };
        const [masses, organs] = [fx.layers.masses as VolumeSolid[], fx.layers.organs as VolumeSolid[]];
        const scene = sceneIn(flat, [...masses, ...organs], fx.layers.viewpoint);
        const layer = (solid: VolumeSolid) => ({ footprint: scene.footprint([solid.id]), depth: scene.front(solid.id) });
        const stack = new Stack(masses.map(layer));
        const at = new Map([...organs].sort((a, b) => scene.front(a.id) - scene.front(b.id)).map((organ) => [organ.id, stack.add(layer(organ))]));
        const rows = organs.map((organ) => {
          const own = layer(organ).footprint.cells;
          const met = masses.flatMap((mass, i) => ([...own.keys()].some((cell) => layer(mass).footprint.cells.has(cell)) ? [[mass.id, stack.order.indexOf(at.get(organ.id)!) > stack.order.indexOf(i) ? "over" : "under"]] : []));
          return [organ.id, Object.fromEntries(met)];
        });
        return agree(rows, fx.expected.layers);
      },
    },
    limbs: {
      subject: () => agree((fx.limbs.shapes as { id: string; bone: string; material: string }[]).map((shape) => bearersOf(fx.limbs.solids as VolumeSolid[], shape, shape.material).map((solid) => solid.id)).concat((fx.limbs.surfaces as { id: string; bone: string; material?: string; filled: boolean }[]).map((shape) => surfaceOf(fx.limbs.solids as VolumeSolid[], shape, shape.material).map((solid) => solid.id))), fx.expected.limbs),
    },
    carrier: {
      subject: () => {
        const flat: Asset = { ...asset, rig: { ...asset.rig, root: "b", bones: [{ id: "b", parent: null, title: { en: "b", de: "b" }, x: 0, y: 0, angleDeg: 0, lengthM: 1, joint: asset.rig.bones[0]!.joint }] } };
        const { wood, lasting, passing, asked, gap } = fx.carrier;
        const organs = organsOf([...lasting, ...passing] as VolumeSolid[]);
        const firm = new Set(organs.filter((organ) => (lasting as VolumeSolid[]).some((solid) => solid.id === organ.solids[0]!.id)));
        const hung = attachmentsOf(flat, wood as VolumeSolid[], organs, gap, firm);
        return agree((asked as string[]).map((id) => round(hung.get(organs.find((organ) => organ.solids[0]!.id === id)!)![0])), fx.expected.carrier);
      },
    },
    styles: {
      subject: () => {
        const stages = season.stages.map((stage) => stage.stage);
        const styles = ["aquarell", "manga", "goofy", "retro", "futuristic"].filter((style) => {
          const { rendition } = read(`../../🗂️catalog/🌳️vegetation/${asset.id}/🎭️styles/${style}/🔣️.json`);
          return stages.every((stage) => seasonedRendition(rendition, asset, season, stateOf(stage)).asset === asset.id);
        });
        const parts = season.parts.flatMap((part) => part.scales["50"].body);
        const own = new Set(parts.map((solid) => solid.id));
        const floating = styles.flatMap((style) => {
          const { rendition } = read(`../../🗂️catalog/🌳️vegetation/${asset.id}/🎭️styles/${style}/🔣️.json`);
          return stages.flatMap((stage) => {
            const made = seasonedRendition(rendition, asset, season, stateOf(stage)).volumes["50"]!.body;
            return detached(asset, rendition.volumes["50"].body, made.filter((solid: VolumeSolid) => own.has(solid.id)), 0.015).map((id) => `${style}/${stage}/${id}`);
          });
        });
        return agree({ styles, refused: styleIssues(asset, season, stages), floating }, fx.expected.styles);
      },
    },
    sight: {
      subject: () => {
        const flat: Asset = { ...asset, rig: { ...asset.rig, root: "b", bones: [{ id: "b", parent: null, title: { en: "b", de: "b" }, x: 0, y: 0, angleDeg: 0, lengthM: 1, joint: asset.rig.bones[0]!.joint }] } };
        const organs = fx.sight.organs as VolumeSolid[];
        const thin = new Set(organs.map((organ) => organ.id));
        const scene = sceneIn(flat, [fx.layers.mass, ...organs], fx.layers.viewpoint, (solid) => thin.has(solid.id), () => false, () => true);
        return agree(organs.map((organ) => scene.shown(organ.id)), fx.expected.sight);
      },
    },
    words: {
      subject: () => agree((fx.words as string[][]).map(([german]) => SEASON_WORDS.de.test(german!)), fx.expected.words),
    },
    courses: {
      subject: () => agree((fx.courses.courses as (number | number[])[]).map((course) => (fx.courses.progress as number[]).map((progress) => round(courseAt(course, progress)))), fx.expected.courses),
    },
    hang: {
      subject: () => {
        const root = { id: "b", parent: null, title: { en: "b", de: "b" }, x: 0, y: 0, angleDeg: 0, lengthM: 1, joint: asset.rig.bones[0]!.joint };
        const flat: Asset = { ...asset, rig: { ...asset.rig, root: "b", bones: [root] } };
        return agree([...detached(flat, fx.hang.plant as VolumeSolid[], fx.hang.added as VolumeSolid[], fx.hang.gap)].sort(), fx.expected.hang);
      },
    },
    colour: {
      subject: () => {
        const given = fx.colour;
        const fallback = fallbackIn({ thermal: { regions: given.regions }, rig: { bones: given.bones }, materials: given.materials.map((id: string) => ({ id })) } as unknown as Asset, given.solids as VolumeSolid[], QUALITY);
        assert.deepEqual(greyIssues(asset, season), []);
        return agree((given.cases as { shape: any; claimed?: string[] }[]).map(({ shape, claimed }) => fallback(shape, claimed === undefined ? undefined : ({ materials: claimed } as never))), fx.expected.colour);
      },
    },
    exact: {
      subject: () => agree((fx.exact.prefixes as string[][]).map((ids) => (fx.exact.ids as string[]).filter((id) => holdsSolid({ id: "t", title: { en: "t", de: "t" }, materials: ["m"], ids, pivot: "centre" }, { id, material: "m" }))), fx.expected.exact),
    },
    girth: {
      subject: () => {
        const rows = (fx.girth.cases as { solid: VolumeSolid; girth: number; axis: [number, number] }[]).map(({ solid, girth, axis }) => {
          const made = girthed(solid, girth, axis, QUALITY);
          return { area: round(measureOf(made, QUALITY).area), views: views(copiesOf(made)) };
        });
        return agree(rows, fx.expected.girth);
      },
    },
    axis: {
      subject: () => agree((fx.axis.organs as VolumeSolid[][]).map((organ) => axisOf(organ.map((solid) => measureOf(solid, QUALITY))).map(round)), fx.expected.axis),
    },
    strokes: {
      subject: () => {
        const frames = { b: { o: [0, 0, 0], u: [1, 0, 0], v: [0, 1, 0], w: [0, 0, 1] } } as never;
        const stroke = { id: "s", bone: "b", role: "detail", z: 1, filled: false, tone: 0.5, kind: "poly", points: fx.strokes.points, closed: false } as never;
        const rows = (fx.strokes.cases as Parameters<typeof scaled>[1][]).map((organ) => (scaled(stroke, organ, "elevation", frames)[0] as unknown as { points: number[][] }).points.map((p) => p.map(round)));
        return agree(rows, fx.expected.strokes);
      },
    },
    pose: {
      subject: () => {
        const given = fx.pose;
        const ids = asset.poses.map((pose) => pose.id);
        const named: Record<string, string> = Object.fromEntries(["sag", "snow", "dry"].map((key, i) => [key, ids[(i + 1) % ids.length]!]));
        if (ids.includes("snow")) named.snow = "snow";
        const posed = structuredClone(season) as any;
        for (const stage of posed.stages) if (given.stages[stage.stage] !== undefined) stage.pose = named[given.stages[stage.stage]];
        for (const [kind, key] of Object.entries(given.weather as Record<string, string>)) posed.weather[kind] = { tissues: {}, parts: [], notes: { en: "n", de: "n" }, ...posed.weather[kind], pose: named[key] };
        assert.deepEqual(seasonIssues(asset, posed, undefined), []);
        const rows = (given.states as { stage: string; snow: number; drought: number }[]).map((state) => {
          const made = seasonedAsset(asset, posed, { ...state, progress: 0.5, frost: 0 });
          const shown = made.presentation.defaultPose;
          const pose = made.poses.find((entry) => entry.id === shown)!;
          assert.equal(pose.key ?? false, false);
          const authored = asset.poses.find((entry) => entry.id === shown)!.loads.some((load) => load.kind === "snow");
          return { shown, snowN: authored ? round(pose.loads.filter((load) => load.kind === "snow").reduce((sum, load) => sum - load.fyN, 0)) : null };
        });
        posed.stages[0].pose = "no-such-pose";
        assert.equal(seasonIssues(asset, posed, undefined).filter((issue) => issue.includes("unknown pose")).length, 1);
        return agree(rows, fx.expected.pose);
      },
    },
    weathered: {
      subject: () => {
        const given = fx.weathered;
        const material = (id: string): Material => ({ id, title: { en: id, de: id }, emissivity: 0.9, colour: "#808080", source: "illustrative" });
        const made = { ...season, materials: [], colours: {}, tissues: given.tissues.map((id: string) => ({ id })), parts: given.parts, stages: [{ stage: "s", ...given.stage }], weather: given.weather } as unknown as Season;
        const rows = (given.states as { progress: number; snow: number; drought: number }[]).map((state) => {
          const looks = appearancesOf(made, { stage: "s", frost: 0, ...state }, new Palette(given.materials.map(material), made), new Map(Object.entries(given.heirs as Record<string, string>)));
          return [...looks.tissues, ...looks.parts].sort(([a], [b]) => (a < b ? -1 : 1)).map(([id, look]) => [id, round(look.share), round(look.size), look.dress("own")]);
        });
        return agree(rows, fx.expected.weathered);
      },
    },
    worn: {
      subject: () => agree([...(fx.worn as VolumeSolid[][]).map((solids) => mostWorn(solids, QUALITY) ?? null), ...(fx.dressed as { solids: VolumeSolid[]; wear: Record<string, string> }[]).map(({ solids, wear }) => mostWorn(solids, QUALITY, (solid) => wear[solid.id]!) ?? null)], fx.expected.worn),
    },
    kept: {
      subject: () => {
        const body = asset.volumes["50"].status === "authored" ? asset.volumes["50"].body : [];
        const own = asset.representations["50"].status === "authored" ? (asset.representations["50"].geometry.elevation ?? []) : [];
        const untouched = own.filter((shape) => shape.filled && shape.kind !== "body" && !season.tissues.some((tissue) => bearersOf(body, shape, shape.material).some((solid) => holdsSolid(tissue, solid)))).map((shape) => shape.id);
        const kept = season.stages.map(({ stage }) => {
          const made = seasonedAsset(asset, season, stateOf(stage)).representations["50"];
          const drawn = new Set(made.status === "authored" ? (made.geometry.elevation ?? []).map((shape) => shape.id) : []);
          return [stage, untouched.filter((id) => drawn.has(id))];
        });
        assert.ok(untouched.length > 0);
        return agree(kept, fx.expected.kept);
      },
    },
    plane: {
      subject: () => agree((fx.plane as { o: [number, number]; u: [number, number]; v: [number, number]; at: [number, number] }[]).map(({ o, u, v, at }) => onPlane(o, u, v, at)?.map(round) ?? null), fx.expected.plane),
    },
    kin: {
      subject: () => {
        const kin = (fx.kin.solids as { material: string; bone: string; at: [number, number, number]; size: number; tissue?: string }[]).map(({ tissue, ...entry }) => ({ ...entry, ...(tissue === undefined ? {} : { tissue: { id: tissue } as never }) }));
        return agree((fx.kin.asked as { material: string; bone: string; at: [number, number, number]; size: number }[]).map((solid) => kinOf(kin, solid, solid.at, solid.size)?.id ?? null), fx.expected.kin);
      },
    },
    heirs: {
      subject: () => {
        const given = fx.heirs;
        const parts = (given.parts as { id: string; region?: string; solids: string[] }[]).map(({ solids, ...part }) => ({ ...part, scales: { "50": { body: solids.map((material) => ({ material })) } } }));
        const heirs = heirsOf({ thermal: { regions: given.regions } } as never, { parts, tissues: given.tissues, colours: given.colours, materials: given.materials } as never);
        return agree([...heirs].sort(), fx.expected.heirs);
      },
    },
    width: {
      subject: () => agree((fx.width as number[][][][]).map((rings) => round(meanWidth(rings.map((ring) => ring.map(([x, y]) => ({ x: x!, y: y! })))))), fx.expected.width),
    },
    underlayer: {
      subject: () => {
        const given = fx.underlayer;
        const plant = read(`../../🗂️catalog/🌳️vegetation/${given.asset}/🔣️.json`).asset as Asset;
        const year = (read(`../../🗂️catalog/🌳️vegetation/${given.asset}/🍂️season/🔣️.json`) as SeasonDocument).season;
        const made = seasonedAsset(plant, year, { ...fx.stages.state, stage: given.stage }).representations["50"];
        const drawn = made.status === "authored" ? (made.geometry[given.view as "plan"] ?? []) : [];
        return agree((given.shapes as string[]).map((id) => !drawn.some((shape) => shape.id === id)), fx.expected.underlayer);
      },
    },
    mixed: {
      subject: () => {
        const given = fx.mixed;
        const plant = read(`../../🗂️catalog/🌳️vegetation/${given.asset}/🔣️.json`).asset as Asset;
        const year = (read(`../../🗂️catalog/🌳️vegetation/${given.asset}/🍂️season/🔣️.json`) as SeasonDocument).season;
        const authored = plant.volumes["50"].status === "authored" ? plant.volumes["50"].body : [];
        const rows: [string, string, string | null][] = [];
        const off = (given.stages as string[]).flatMap((stage) => {
          const made = seasonedAsset(plant, year, { ...fx.stages.state, stage });
          const worn = new Map((made.volumes["50"].status === "authored" ? made.volumes["50"].body : []).map((solid) => [solid.id, solid.material]));
          const drawn = made.representations["50"].status === "authored" ? (made.representations["50"].geometry[given.view as "elevation"] ?? []) : [];
          for (const shape of plant.representations["50"].status === "authored" ? (plant.representations["50"].geometry[given.view as "elevation"] ?? []) : []) {
            const [solid, ...others] = surfaceOf(authored, shape, shape.material);
            if (shape.filled && shape.material !== undefined && solid !== undefined && others.length === 0 && year.tissues.some((tissue) => holdsSolid(tissue, solid))) rows.push([stage, shape.id, worn.get(solid.id) ?? null]);
          }
          const wanted = new Map(rows.filter(([at]) => at === stage).map(([, id, material]) => [id, material]));
          return drawn.filter((shape) => shape.filled && (wanted.get(shape.id) ?? shape.material) !== shape.material).map((shape) => `${stage}/${shape.id}`);
        });
        assert.ok(rows.length > 0);
        return agree({ worn: rows, off }, fx.expected.mixed);
      },
    },
    outlived: {
      subject: () => {
        const stale: string[] = [];
        const plants = (fx.outlived.plants as { asset: string; stages: string[]; scales: (50 | 100 | 200 | 500)[] }[]).flatMap(({ asset: id, stages, scales }) => {
          const plant = read(`../../🗂️catalog/🌳️vegetation/${id}/🔣️.json`).asset as Asset;
          const year = (read(`../../🗂️catalog/🌳️vegetation/${id}/🍂️season/🔣️.json`) as SeasonDocument).season;
          const leafy = new Set(plant.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.material));
          const renditions = [...renditionsOf(id)].sort((a, b) => (a.entry.id < b.entry.id ? -1 : 1));
          stale.push(...outlivedIssues(plant, year, stages, scales));
          return stages.flatMap((stage) => {
            const state = { ...fx.stages.state, stage };
            const made = seasonedAsset(plant, year, state);
            return scales.map((scale) => {
              const [authored, now] = [plant.volumes[`${scale}`], made.volumes[`${scale}`]];
              assert.ok(authored.status === "authored" && now.status === "authored");
              const there = new Set(now.body.map((solid) => solid.id));
              const left = authored.body.filter((solid) => leafy.has(solid.material) && there.has(solid.id)).length;
              const bare = left > 0 ? null : renditions.flatMap(({ entry, rendition }) => {
                const own = rendition.volumes[`${scale}`];
                if (own === undefined) return [];
                const stay = new Set(seasonedRendition(rendition, plant, year, state).volumes[`${scale}`]!.body.map((solid) => solid.id));
                return [[entry.id, own.body.filter((solid) => leafy.has(solid.material) && stay.has(solid.id)).length]];
              });
              return [id, stage, scale, left, bare];
            });
          });
        });
        return agree({ plants, stale }, fx.expected.outlived);
      },
    },
    standing: {
      subject: () => {
        const given = fx.standing;
        const kin = (given.solids as { material: string; bone: string; at: [number, number, number]; size: number; tissue?: string }[]).map(({ tissue, ...entry }) => ({ ...entry, ...(tissue === undefined ? {} : { tissue: { id: tissue } as never }) }));
        return agree((given.asked as { material: string; bone: string; at: [number, number, number]; size: number }[]).map((solid) => kinOf(standingFor(kin, solid.material, new Set(given.leafy)), solid, solid.at, solid.size)?.id ?? null), fx.expected.standing);
      },
    },
    outliving: {
      subject: () => agree((fx.outliving.cases as { plant: VolumeSolid[]; left: string[]; own: VolumeSolid[]; kept: string[] }[]).map(({ plant, left, own, kept }) => outliving(plant, new Set(left), own, new Set(kept), new Set(fx.outliving.leafy))), fx.expected.outliving),
    },
    stems: {
      subject: () => {
        const rings = (groups: [number, number][][][]) => groups.map((group) => group.map((ring) => ring.map(([x, y]) => ({ x, y }))));
        return agree((fx.stems as { wood: [number, number][][][]; drawn: [number, number][][][]; top: number; bands: number }[]).map(({ wood, drawn, top, bands }) => stemGaps(rings(wood), rings(drawn), top, bands).map(round)), fx.expected.stems);
      },
    },
    pens: {
      subject: () => agree(thinPens(fx.pens), fx.expected.pens),
    },
    blades: {
      subject: () => agree((fx.blades as VolumeSolid[]).map((solid) => round(bladeWidth(solid, QUALITY))), fx.expected.blades),
    },
    standins: {
      subject: () => agree((fx.standins as { share: number; size: number; each: number; count: number }[]).map(({ each, count, ...look }) => { const { share, size } = standInLook(look, each, count); return [round(share), round(size)]; }), fx.expected.standins),
    },
    dyes: {
      subject: () => agree((fx.dyes as [string | null, string, string][]).map(([before, after, own]) => redyedIn(before ?? undefined, after, own)), fx.expected.dyes),
    },
    laced: {
      subject: () => {
        const ring = (points: [number, number][]) => points.map(([x, y]) => ({ x, y }));
        const box = (points: readonly { x: number; y: number }[]) => ({ minX: Math.min(...points.map((p) => p.x)), maxX: Math.max(...points.map((p) => p.x)), minY: Math.min(...points.map((p) => p.y)), maxY: Math.max(...points.map((p) => p.y)) });
        assert.equal(LACED_SHARE, fx.laced.share);
        return agree(
          (fx.laced.cases as { core: [number, number][]; lace: [number, number][][] }[]).map(({ core, lace }) => {
            const own = ring(core);
            const hiders = lace.map((points) => ({ rings: [ring(points)], box: box(ring(points)) }));
            const share = hiddenShare([own], visibleRuns(own, true, hiders, 1e-4).map((run) => (run.closed && run.points.length > 0 ? [...run.points, run.points[0]!] : run.points)));
            return [Math.round(share * 1000) / 1000, share >= LACED_SHARE];
          }),
          fx.expected.laced,
        );
      },
    },
    split: {
      subject: () => {
        const plant = read(`../../🗂️catalog/🌳️vegetation/${fx.split.asset}/🔣️.json`).asset as Asset;
        const shape = { id: "both", bone: fx.split.bone, role: "body", z: 1, filled: true, tone: 0.5, kind: "body", of: fx.split.of };
        const drawn = structuredClone(plant) as any;
        drawn.representations["50"].geometry.elevation = [shape];
        const still = { ...season, asset: plant.id, parts: [], tissues: [], weather: {}, stages: season.stages.map((stage) => ({ ...stage, tissues: {}, parts: {} })) } as Season;
        const made = seasonedAsset(drawn as Asset, still, stateOf("flowering")).representations["50"];
        assert.ok(made.status === "authored");
        const rows = (made.geometry.elevation as readonly { readonly material?: string; readonly of: readonly string[] }[]).map((entry) => [entry.material, [...entry.of].sort()] as const).sort((a, b) => (a[0]! < b[0]! ? -1 : 1));
        return agree(rows, fx.expected.split);
      },
    },
    ranks: {
      subject: () => {
        const ranks = ranksOf(fx.ranks.ids);
        return agree((fx.ranks.shares as number[]).map((share) => (fx.ranks.ids as string[]).filter((id) => ranks.get(id)! < share).sort()), fx.expected.ranks);
      },
    },
    organs: {
      subject: () => agree([...organsOf(fx.organs.solids as VolumeSolid[]), ...organsOf(fx.organs.segmented as VolumeSolid[], true)].map((organ) => [organ.bone, organ.key, organ.solids.map((solid) => solid.id)]), fx.expected.organs),
    },
    resize: {
      subject: () => {
        const solids = new Map((fx.resize.solids as VolumeSolid[]).map((solid) => [solid.id, solid]));
        const rows = (fx.resize.cases as { solid: string; size: number; pivot: "centre" | "base" }[]).map(({ solid: id, size, pivot }) => {
          const solid = solids.get(id)!;
          const at = measureOf(solid, QUALITY)[pivot];
          const made = resized(solid, size, at);
          const points = copiesOf(made);
          return { pivot: at.map(round), area: round(measureOf(made, QUALITY).area), views: Object.fromEntries(Object.entries(AXES).map(([view, [a, b]]) => [view, hull(points.map((p) => [p[a]!, p[b]!] as const))])) };
        });
        return agree(rows, fx.expected.resize);
      },
    },
    blend: {
      subject: () => {
        const material = (id: string, colour: string): Material => ({ id, title: { en: id, de: id }, emissivity: 0.9, colour, source: "illustrative" });
        const palette = new Palette([material("from", fx.blend.from), material("to", fx.blend.to)], { ...season, materials: [], colours: {} });
        const colours = Array.from({ length: 9 }, (_, step) => palette.of(palette.blend("from", "to", step)).colour);
        assert.equal(palette.blend("from", "to", 3), "from-to-to-3");
        assert.equal(palette.materials.length, 9);
        return agree(colours, fx.expected.blend);
      },
    },
    schema: {
      subject: () => {
        const validate = seasonValidator();
        const verdicts = (fx.schema.cases as { path: (string | number)[]; value?: unknown; delete?: boolean }[]).map(({ path, value, delete: removed }) => {
          const copy = structuredClone(document) as any;
          if (path.length > 0) {
            let at = copy;
            for (const key of path.slice(0, -1)) at = at[key];
            if (removed) delete at[path.at(-1)!];
            else at[path.at(-1)!] = value;
          }
          return validate(copy).length === 0;
        });
        return agree(verdicts, fx.expected.schema);
      },
    },
    stages: {
      subject: () => {
        const authored = asset.volumes["50"].status === "authored" ? asset.volumes["50"].body : [];
        const gone = Object.fromEntries(
          season.stages.map(({ stage }) => {
            const volume = seasonedAsset(asset, season, stateOf(stage)).volumes["50"];
            const left = new Set(volume.status === "authored" ? volume.body.map((solid) => solid.id) : []);
            return [stage, authored.filter((solid) => !left.has(solid.id)).map((solid) => solid.id).sort()];
          }),
        );
        return agree(gone, fx.expected.stages);
      },
    },
    seasoned: {
      subject: () => {
        const bloom = seasonedAsset(asset, season, stateOf("flowering"));
        const winter = seasonedAsset(asset, season, stateOf("winter-rest"));
        const pruned = seasonedAsset(asset, season, stateOf("pruned"));
        const spikes = pruned.thermal.regions.find((region) => region.id === "flower-spikes")!;
        const calm = pruned.poses.find((pose) => pose.id === "calm")!;
        const emitter = pruned.thermal.emitters.find((entry) => entry.region === "flower-spikes")!;
        const rest = (representation: Asset["representations"]["50"]) => (representation.status === "authored" ? representation.geometry.elevation : []);
        const moved = structuredClone(season) as any;
        const head = moved.parts[0].scales["50"].body.find((solid: VolumeSolid) => solid.id === "head-front-1");
        head.p0 = [0.9, 0.9, 0];
        head.p1 = [0.95, 0.9, 0];
        assert.deepEqual(seasonIssues(asset, season, undefined), []);
        const loose = seasonIssues(asset, moved, undefined).flatMap((issue) => (issue.startsWith("part seed-heads at 1:50") && issue.includes("touch neither") ? issue.split(": ").at(-1)!.split(", ") : []));
        return agree(
          {
            authored: { sameVolume: bloom.volumes["50"] === asset.volumes["50"], sameShapes: rest(bloom.representations["50"]) === rest(asset.representations["50"]), rigUnchanged: JSON.stringify(bloom.rig) === JSON.stringify(asset.rig), cached: bloom === seasonedAsset(asset, season, { ...stateOf("flowering"), progress: 0.52 }) },
            title: winter.poses.find((pose) => pose.id === "calm")!.title,
            offered: winter.poses.filter((pose) => !pose.key).map((pose) => pose.id).sort(),
            snowPoseLoads: [...new Set(winter.poses.find((pose) => pose.id === "snow")!.loads.map((load) => load.kind))].sort(),
            bare: { exposed: calm.thermal.regions["flower-spikes"]!.exposedFraction, emitter: calm.thermal.emitters[emitter.id], areaPositive: spikes.areaM2 > 0 },
            detached: loose,
          },
          fx.expected.seasoned,
        );
      },
    },
  },
});
