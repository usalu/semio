/** 🗺️ The layout rules of a house: references, room areas, overlaps and sizes, reachability, daylight, openings, door swings, furniture, stairs, circulation and the agreement of the printed floor plans with the layout.
 *
 * A storey without a layout is judged by `house-layout-required` alone; the rules that need the whole house (reachability, bathrooms, circulation) run once every storey has one.
 *
 * @see ../🟦️.ts — `houseIssues` appends these findings
 * @see ./📐️geometry/🟦️.ts — the plane geometry
 * @see ../../../../🧪️tests/🏠️house-layout/🟦️.ts — the vectors
 */
import type { Asset, DrawingText, Layout, LayoutFixture, LayoutOpening, LayoutRoom, Stair, Storey, Text } from "../../../../🧬️schema/🟦️.ts";
import type { Point } from "../../../🔗️contracts/🟦️.ts";
import type { Issue } from "../../🟦️.ts";
import { ringArea } from "../../../🔺️polygon/🟦️.ts";
import { areaOf, bounds, boundaryDistance, distance, edges, inscribedDiameter, inside, inward, isOutline, orientedBox, outsideArea, overlapArea, plus, point, separated, sharedLength, swingSector, unit, wallOf, zoneBefore, type Ring, type Segment } from "./📐️geometry/🟦️.ts";

/** 🏷️ The ids of the issue codes of the layout rules, in rule order. */
export const LAYOUT_CODES = ["house-layout-required", "house-layout-reference", "house-room-area", "house-room-overlap", "house-room-size", "house-room-unreachable", "house-room-through", "house-bathroom-access", "house-room-daylight", "house-opening-position", "house-opening-height", "house-door-width", "house-door-swing", "house-fixture-room", "house-fixture-clearance", "house-stair", "house-circulation-share", "house-layout-drawing"] as const;

/** 🔒️ Whether every house must carry a layout for every storey and stairs joining them. */
export const LAYOUT_REQUIRED: boolean = true;

/** 📐️ The smallest floor area in m² and clear width in metres of a room by its use. */
export const ROOM_MINIMA: Partial<Record<LayoutRoom["use"], readonly [number, number]>> = { living: [18, 3.4], "open-plan": [28, 3.6], kitchen: [8, 2.2], dining: [9, 2.6], bedroom: [11, 2.7], guest: [10, 2.6], study: [8, 2.3], bathroom: [4, 1.7], wc: [1.4, 0.9], entrance: [4, 1.4], corridor: [0, 1], garage: [16, 2.8] };

const AREA_TOLERANCE_M2 = 0.05;
const OVERLAP_M2 = 0.02;
const WALL_REACH_M = 0.6;
const ZONE_WALL_M = 0.35;
const PATH_WIDTH_M = 0.7;
const DAYLIGHT_SHARE = 0.1;
const CIRCULATION_SHARE = 0.25;
const HEADROOM_M = 2;
const WINDOW_HEIGHT_M = 0.2;
const HEIGHT_HAIR_M = 0.001;
const HAIR_M = 0.005;

const PRIVATE_USES: readonly string[] = ["bedroom", "guest", "bathroom", "wc"];
const OPEN_AIR: readonly string[] = ["loggia", "terrace"];
const DAYLIGHT_USES: readonly string[] = ["living", "dining", "kitchen", "open-plan", "bedroom", "guest", "study"];
const CIRCULATION_USES: readonly string[] = ["entrance", "corridor", "gallery"];
const ENSUITE_USES: readonly string[] = ["bathroom", "wc", "dressing"];
const TUCKED = ["chair", "bench"];
const TOPS = ["table", "desk", "island"];
const OUTSIDE = "outside";

type Add = (path: string, code: (typeof LAYOUT_CODES)[number], en: string, de: string, data?: Issue["data"]) => void;
type Room = LayoutRoom & { readonly ring: Ring };
type Fixture = LayoutFixture & { readonly ring: Ring; readonly path: string };
type Flight = { readonly stair: Stair; readonly ring: Ring; readonly well: Ring };
type Level = { readonly storey: Storey; readonly path: string; readonly layout: Layout; readonly rooms: ReadonlyMap<string, Room>; readonly fixtures: readonly Fixture[]; readonly openings: readonly (LayoutOpening & { readonly segment: Segment; readonly path: string })[] };

const fixed = (value: number, digits = 2): readonly [string, string] => [value.toFixed(digits), value.toFixed(digits).replace(".", ",")];
const oriented = (ring: Ring): Ring => (ringArea(ring) < 0 ? [...ring].reverse() : ring);
const node = (storey: string, room: string): string => `${storey}/${room}`;
const passable = (opening: LayoutOpening): boolean => opening.kind !== "window";
const clearHeight = (opening: LayoutOpening): number => opening.headM - (opening.sillM ?? 0);
const lowestClear = (opening: LayoutOpening): number => (passable(opening) ? HEADROOM_M : WINDOW_HEIGHT_M);
const misheight = (opening: LayoutOpening, storey: Storey): boolean => clearHeight(opening) < lowestClear(opening) - HEIGHT_HAIR_M || opening.headM > storey.heightM + HEIGHT_HAIR_M;

function unique(items: readonly { readonly id: string }[], path: string, add: Add): void {
  const seen = new Set<string>();
  items.forEach(({ id }, index) => {
    if (seen.has(id)) add(`${path}[${index}].id`, "house-layout-reference", `The id "${id}" is used more than once in ${path}.`, `Die Id "${id}" wird in ${path} mehrfach verwendet.`);
    seen.add(id);
  });
}

function levelOf(storey: Storey, index: number, add: Add): Level | undefined {
  const layout = storey.layout;
  if (layout === undefined) return undefined;
  const path = `building.storeys[${index}].layout`;
  unique(layout.rooms, `${path}.rooms`, add);
  unique(layout.openings, `${path}.openings`, add);
  unique(layout.fixtures, `${path}.fixtures`, add);
  const rooms = new Map<string, Room>();
  layout.rooms.forEach((room, at) => {
    const ring = room.outline.map(point);
    if (room.id === OUTSIDE) add(`${path}.rooms[${at}].id`, "house-layout-reference", `"${OUTSIDE}" names the outdoors and is no room id.`, `"${OUTSIDE}" bezeichnet den Aussenraum und ist keine Raum-Id.`);
    if (!isOutline(ring)) add(`${path}.rooms[${at}].outline`, "house-room-area", `The outline of room "${room.id}" is no simple counter-clockwise polygon.`, `Der Umriss des Raums "${room.id}" ist kein einfaches Polygon im Gegenuhrzeigersinn.`);
    else rooms.set(room.id, { ...room, ring });
  });
  const known = new Set(layout.rooms.map((room) => room.id));
  const missing = (at: string, id: string): void => add(at, "house-layout-reference", `Storey "${storey.id}" has no room "${id}".`, `Geschoss "${storey.id}" hat keinen Raum "${id}".`);
  layout.rooms.forEach((room, at) => {
    if (room.ensuiteOf === undefined) return;
    const owner = layout.rooms.find((other) => other.id === room.ensuiteOf);
    if (owner === undefined) missing(`${path}.rooms[${at}].ensuiteOf`, room.ensuiteOf);
    else if (!ENSUITE_USES.includes(room.use) || (owner.use !== "bedroom" && owner.use !== "guest")) add(`${path}.rooms[${at}].ensuiteOf`, "house-layout-reference", `Only a bathroom, wc or dressing room is the ensuite of a bedroom or guest room; "${room.id}" (${room.use}) names "${owner.id}" (${owner.use}).`, `Nur Bad, WC oder Ankleide gehören als Ensuite zu einem Schlaf- oder Gästezimmer; "${room.id}" (${room.use}) nennt "${owner.id}" (${owner.use}).`);
  });
  const openings = layout.openings.map((opening, at) => ({ ...opening, segment: { a: point(opening.line[0]), b: point(opening.line[1]) }, path: `${path}.openings[${at}]` }));
  for (const opening of openings) {
    for (const side of opening.between) if (side !== OUTSIDE && !known.has(side)) missing(`${opening.path}.between`, side);
    if (opening.between[0] === opening.between[1]) add(`${opening.path}.between`, "house-layout-reference", `Opening "${opening.id}" joins "${opening.between[0]}" with itself.`, `Öffnung "${opening.id}" verbindet "${opening.between[0]}" mit sich selbst.`);
    if (opening.swing !== undefined && !opening.between.includes(opening.swing.into)) add(`${opening.path}.swing.into`, "house-layout-reference", `Door "${opening.id}" swings into "${opening.swing.into}", which it does not join.`, `Tür "${opening.id}" schlägt nach "${opening.swing.into}" auf, das sie nicht verbindet.`);
  }
  const fixtures: Fixture[] = [];
  layout.fixtures.forEach((fixture, at) => {
    const here = `${path}.fixtures[${at}]`;
    if (!known.has(fixture.room)) missing(`${here}.room`, fixture.room);
    const ring = oriented(fixture.outline.map(point));
    if (!isOutline(ring)) add(`${here}.outline`, "house-fixture-room", `The footprint of fixture "${fixture.id}" is no simple polygon with an area.`, `Der Umriss der Einrichtung "${fixture.id}" ist kein einfaches Polygon mit Fläche.`);
    else fixtures.push({ ...fixture, ring, path: here });
  });
  return { storey, path, layout, rooms, openings, fixtures };
}

function roomRules(level: Level, add: Add): void {
  const rooms = [...level.rooms.values()];
  level.layout.rooms.forEach((declared, at) => {
    const room = level.rooms.get(declared.id);
    if (room === undefined) return;
    const path = `${level.path}.rooms[${at}]`;
    const area = areaOf(room.ring);
    if (Math.abs(area - room.areaM2) > AREA_TOLERANCE_M2 + 1e-9) add(`${path}.areaM2`, "house-room-area", `Room "${room.id}" states ${fixed(room.areaM2)[0]} m², its outline has ${fixed(area)[0]} m².`, `Raum "${room.id}" nennt ${fixed(room.areaM2)[1]} m², sein Umriss hat ${fixed(area)[1]} m².`, { stated: room.areaM2, measured: area });
    const minimum = ROOM_MINIMA[room.use];
    if (minimum !== undefined) {
      const [least, width] = minimum;
      if (area < least - AREA_TOLERANCE_M2) add(path, "house-room-size", `Room "${room.id}" (${room.use}) has ${fixed(area)[0]} m²; at least ${least} m².`, `Raum "${room.id}" (${room.use}) hat ${fixed(area)[1]} m²; mindestens ${least} m².`, { measured: area, minimum: least });
      const clear = inscribedDiameter(room.ring);
      if (clear < width - 0.01) add(path, "house-room-size", `Room "${room.id}" (${room.use}) is ${fixed(clear)[0]} m wide at its widest; at least ${width} m clear.`, `Raum "${room.id}" (${room.use}) ist an der breitesten Stelle ${fixed(clear)[1]} m breit; mindestens ${fixed(width, 1)[1]} m lichte Breite.`, { measured: clear, minimum: width });
    }
    const ways = level.openings.filter((opening) => passable(opening) && opening.between.includes(room.id));
    for (const index of separated(room.ring, ways.map((opening) => opening.segment), PATH_WIDTH_M)) add(path, "house-room-size", `Room "${room.id}" pinches below ${PATH_WIDTH_M} m between the openings "${ways[0]!.id}" and "${ways[index]!.id}".`, `Raum "${room.id}" verengt sich zwischen den Öffnungen "${ways[0]!.id}" und "${ways[index]!.id}" unter ${fixed(PATH_WIDTH_M, 1)[1]} m.`);
  });
  rooms.forEach((room, i) => {
    for (const other of rooms.slice(i + 1)) {
      const shared = overlapArea(room.ring, other.ring);
      if (shared > OVERLAP_M2) add(`${level.path}.rooms`, "house-room-overlap", `Rooms "${room.id}" and "${other.id}" overlap by ${fixed(shared)[0]} m².`, `Die Räume "${room.id}" und "${other.id}" überlappen um ${fixed(shared)[1]} m².`, { measured: shared });
    }
  });
}

function openingRules(level: Level, add: Add): void {
  for (const opening of level.openings) {
    const { segment, id, kind } = opening;
    const width = distance(segment.a, segment.b);
    const sides = opening.between.flatMap((side) => level.rooms.get(side) ?? []);
    const exterior = opening.between.includes(OUTSIDE);
    const middle = plus(segment.a, unit(segment), width / 2);
    for (const room of sides) {
      const wall = wallOf(segment, room.ring, WALL_REACH_M);
      if (wall === undefined) add(`${opening.path}.line`, "house-opening-position", `The line of opening "${id}" does not lie in a wall of room "${room.id}" (parallel, within ${WALL_REACH_M} m, on its whole length; nearest wall ${fixed(Math.max(boundaryDistance(segment.a, room.ring), boundaryDistance(segment.b, room.ring)))[0]} m).`, `Die Linie der Öffnung "${id}" liegt in keiner Wand des Raums "${room.id}" (parallel, höchstens ${fixed(WALL_REACH_M, 1)[1]} m entfernt, auf ganzer Länge; nächste Wand ${fixed(Math.max(boundaryDistance(segment.a, room.ring), boundaryDistance(segment.b, room.ring)))[1]} m).`);
      else if (exterior) {
        const out = plus(middle, inward(wall), -0.45);
        const beyond = [...level.rooms.values()].find((other) => other !== room && !OPEN_AIR.includes(other.use) && inside(out, other.ring));
        if (beyond !== undefined) add(`${opening.path}.between`, "house-opening-position", `Opening "${id}" is declared to the outside, but room "${beyond.id}" lies behind it.`, `Öffnung "${id}" ist nach aussen erklärt, dahinter liegt aber der Raum "${beyond.id}".`);
      }
    }
    if (kind === "window") continue;
    const entrance = kind === "door" && exterior && sides.some((room) => room.use === "entrance");
    const [least, most] = entrance ? [1, 1.4] : kind === "door" ? [0.8, exterior || sides.some((room) => OPEN_AIR.includes(room.use)) ? 1.4 : 1] : kind === "sliding" && !exterior ? [0.8, Infinity] : [0.9, Infinity];
    if (width < least - HAIR_M || width > most + HAIR_M) {
      const range = (l: 0 | 1): string => (most === Infinity ? `≥ ${fixed(least)[l]}` : `${fixed(least)[l]}–${fixed(most)[l]}`);
      add(`${opening.path}.line`, "house-door-width", `${entrance ? "Entrance door" : kind} "${id}" is ${fixed(width)[0]} m wide; ${range(0)} m.`, `${entrance ? "Eingangstür" : "Öffnung"} "${id}" (${kind}) ist ${fixed(width)[1]} m breit; ${range(1)} m.`, { measured: width, minimum: least });
    }
  }
}

function heightRules(level: Level, add: Add): void {
  for (const opening of level.openings.filter((item) => misheight(item, level.storey))) {
    const { id, kind, headM, sillM = 0 } = opening;
    const [least, storey] = [lowestClear(opening), level.storey.heightM];
    add(`${opening.path}.headM`, "house-opening-height", `The ${kind} "${id}" has its head at ${fixed(headM)[0]} m and its sill at ${fixed(sillM)[0]} m above the floor; the head (top edge) lies at least ${fixed(least)[0]} m above the sill and at most at the storey height ${fixed(storey)[0]} m.`, `Die Öffnung "${id}" (${kind}) hat ihren Sturz bei ${fixed(headM)[1]} m und ihre Brüstung bei ${fixed(sillM)[1]} m über dem Boden; der Sturz (Oberkante) liegt mindestens ${fixed(least)[1]} m über der Brüstung und höchstens auf der Geschosshöhe ${fixed(storey)[1]} m.`, { measured: clearHeight(opening), minimum: least });
  }
}

/** 🌀️ What a door sweeps: the quarter disc of its leaf, moved onto the face of the room it opens into (`room` undefined: it opens outdoors); undefined without a swing or a wall. */
function doorSweep(level: Level, opening: Level["openings"][number]): { readonly room: Room | undefined; readonly sector: Ring } | undefined {
  const { swing, segment } = opening;
  if (swing === undefined) return undefined;
  const hinged = swing.hinge === "start" ? segment : { a: segment.b, b: segment.a };
  const room = level.rooms.get(swing.into);
  const base = room ?? level.rooms.get(opening.between.find((side) => side !== swing.into) ?? "");
  const wall = base === undefined ? undefined : wallOf(segment, base.ring, WALL_REACH_M);
  if (wall === undefined) return undefined;
  const into = inward(wall);
  return { room, sector: swingSector(hinged, room === undefined ? { x: -into.x, y: -into.y } : into, room === undefined ? undefined : wall) };
}

function swingRules(level: Level, flights: readonly Flight[], add: Add): void {
  const sectors: { readonly id: string; readonly ring: Ring }[] = [];
  const stairs = flights.flatMap(({ stair, ring, well }) => (stair.from.storey === level.storey.id ? [{ id: stair.id, ring }] : stair.to.storey === level.storey.id ? [{ id: stair.id, ring: well }] : []));
  for (const opening of level.openings) {
    if (opening.kind !== "door") continue;
    const { swing, segment, id, path } = opening;
    if (swing === undefined) {
      add(path, "house-door-swing", `Door "${id}" states no swing.`, `Tür "${id}" nennt keinen Aufschlag.`);
      continue;
    }
    const swept = doorSweep(level, opening);
    if (swept === undefined) continue;
    const { room, sector } = swept;
    const hit = (what: string, was: string, area: number): void => add(`${path}.swing`, "house-door-swing", `The leaf of door "${id}" hits ${what} (${fixed(area)[0]} m² of its sweep).`, `Das Blatt der Tür "${id}" trifft ${was} (${fixed(area)[1]} m² des Schwenkbereichs).`, { measured: area });
    if (room !== undefined) {
      const out = outsideArea(sector, room.ring);
      if (out > OVERLAP_M2) hit(`the walls of room "${room.id}"`, `die Wände des Raums "${room.id}"`, out);
      for (const fixture of level.fixtures) {
        const shared = fixture.room === room.id ? overlapArea(sector, fixture.ring) : 0;
        if (shared > HAIR_M) hit(`fixture "${fixture.id}"`, `die Einrichtung "${fixture.id}"`, shared);
      }
    }
    for (const stair of stairs) {
      const shared = overlapArea(sector, stair.ring);
      if (shared > HAIR_M) hit(`stair "${stair.id}"`, `die Treppe "${stair.id}"`, shared);
    }
    for (const swept of sectors) {
      const shared = overlapArea(sector, swept.ring);
      if (shared > HAIR_M) hit(`the leaf of door "${swept.id}"`, `das Blatt der Tür "${swept.id}"`, shared);
    }
    sectors.push({ id, ring: sector });
  }
}

const sides = (ring: Ring): Segment[] => edges(orientedBox(ring));
const long = (ring: Ring): number => Math.max(...sides(ring).map((side) => distance(side.a, side.b)));
const short = (ring: Ring): number => Math.min(...sides(ring).map((side) => distance(side.a, side.b)));
const runLength = (ring: Ring): number => (areaOf(ring) < 0.9 * areaOf(orientedBox(ring)) ? Math.max(long(ring), areaOf(ring) / 0.65) : long(ring));

function furnishingRules(level: Level, flights: readonly Flight[], add: Add): void {
  const stairs = flights.flatMap(({ stair, ring, well }) => (stair.from.storey === level.storey.id ? [{ id: stair.id, ring }] : stair.to.storey === level.storey.id ? [{ id: stair.id, ring: well }] : []));
  level.fixtures.forEach((fixture, i) => {
    const room = level.rooms.get(fixture.room);
    if (room !== undefined) {
      const out = outsideArea(fixture.ring, room.ring);
      if (out > 0.01) add(fixture.path, "house-fixture-room", `Fixture "${fixture.id}" sticks ${fixed(out)[0]} m² out of room "${room.id}".`, `Die Einrichtung "${fixture.id}" ragt ${fixed(out)[1]} m² aus dem Raum "${room.id}".`, { measured: out });
    }
    for (const other of level.fixtures.slice(i + 1)) {
      if ((TUCKED.includes(fixture.kind) && TOPS.includes(other.kind)) || (TUCKED.includes(other.kind) && TOPS.includes(fixture.kind))) continue;
      const shared = overlapArea(fixture.ring, other.ring);
      if (shared > 0.01) add(fixture.path, "house-fixture-room", `Fixtures "${fixture.id}" and "${other.id}" overlap by ${fixed(shared)[0]} m².`, `Die Einrichtungen "${fixture.id}" und "${other.id}" überlappen um ${fixed(shared)[1]} m².`, { measured: shared });
    }
    for (const stair of stairs) {
      const shared = overlapArea(fixture.ring, stair.ring);
      if (shared > 0.01) add(fixture.path, "house-fixture-room", `Fixture "${fixture.id}" stands ${fixed(shared)[0]} m² in stair "${stair.id}".`, `Die Einrichtung "${fixture.id}" steht ${fixed(shared)[1]} m² in der Treppe "${stair.id}".`, { measured: shared });
    }
  });
  const kitchens = [...level.rooms.values()].some((room) => room.use === "kitchen");
  for (const room of level.rooms.values()) {
    const own = level.fixtures.filter((fixture) => fixture.room === room.id);
    const has = (...kinds: LayoutFixture["kind"][]): boolean => own.some((fixture) => kinds.includes(fixture.kind));
    const lacks = (en: string, de: string): void => add(`${level.path}.rooms`, "house-fixture-room", `Room "${room.id}" (${room.use}) lacks ${en}.`, `Dem Raum "${room.id}" (${room.use}) fehlt ${de}.`);
    const dressed = [...level.rooms.values()].some((other) => other.use === "dressing" && other.ensuiteOf === room.id && level.fixtures.some((fixture) => fixture.room === other.id && fixture.kind === "wardrobe"));
    if ((room.use === "bedroom" || room.use === "guest") && !has("bed")) lacks("a bed", "ein Bett");
    if ((room.use === "bedroom" || room.use === "guest") && !has("wardrobe") && !dressed) lacks("a wardrobe (or an ensuite dressing room with one)", "ein Schrank (oder eine Ensuite-Ankleide mit Schrank)");
    if ((room.use === "bathroom" || room.use === "wc") && !has("toilet")) lacks("a toilet", "eine Toilette");
    if ((room.use === "bathroom" || room.use === "wc") && !has("basin")) lacks("a basin", "ein Waschbecken");
    if (room.use === "bathroom" && !has("bath", "shower")) lacks("a bath or shower", "eine Wanne oder Dusche");
    if (room.use === "kitchen" || (room.use === "open-plan" && !kitchens)) {
      const run = own.filter((fixture) => fixture.kind === "kitchen-run").reduce((sum, fixture) => sum + runLength(fixture.ring), 0);
      if (run < 3 - HAIR_M) lacks(`3 m of kitchen run (it has ${fixed(run)[0]} m)`, `eine Küchenzeile von 3 m (vorhanden sind ${fixed(run)[1]} m)`);
    }
    if ((room.use === "dining" || room.use === "open-plan") && !has("table")) lacks("a dining table", "ein Esstisch");
    if ((room.use === "living" || room.use === "open-plan") && !has("sofa")) lacks("a sofa", "ein Sofa");
    const free = (zone: Ring, self: Fixture): boolean => outsideArea(zone, room.ring) <= 0.01 && level.fixtures.every((other) => other === self || TUCKED.includes(other.kind) || overlapArea(zone, other.ring) <= HAIR_M) && stairs.every((stair) => overlapArea(zone, stair.ring) <= HAIR_M);
    for (const fixture of own) {
      const blocked = (en: string, de: string): void => add(fixture.path, "house-fixture-clearance", `Fixture "${fixture.id}" (${fixture.kind}) lacks ${en}.`, `Der Einrichtung "${fixture.id}" (${fixture.kind}) fehlt ${de}.`);
      const around = sides(fixture.ring);
      const length = (side: Segment): number => distance(side.a, side.b);
      const walled = (side: Segment): boolean => boundaryDistance(plus(side.a, unit(side), length(side) / 2), room.ring) <= 0.1;
      if (fixture.kind === "toilet" || fixture.kind === "basin") {
        const wanted = fixture.kind === "toilet" ? short(fixture.ring) : long(fixture.ring);
        const fronts = around.filter((side, index) => Math.abs(length(side) - wanted) < 0.01 && walled(around[(index + 2) % 4]!));
        if (!(fronts.length > 0 ? fronts : around).some((side) => free(zoneBefore(side, 0.6), fixture))) blocked("0.6 m of free floor in front", "0,6 m freie Fläche davor");
      }
      if (fixture.kind === "bed") {
        const flanks = around.filter((side) => Math.abs(length(side) - long(fixture.ring)) < 0.01);
        const open = flanks.filter((side) => free(zoneBefore(side, 0.6, 0.6), fixture) || free(zoneBefore(side, 0.6, 0, length(side) - 0.6), fixture)).length;
        const needed = short(fixture.ring) >= 1.4 - HAIR_M ? 2 : 1;
        if (open < needed) blocked(`0.6 m beside ${needed === 2 ? "both long sides" : "one long side"} (free on ${open})`, `0,6 m neben ${needed === 2 ? "beiden Längsseiten" : "einer Längsseite"} (frei auf ${open})`);
      }
      if (fixture.kind === "island") {
        for (const run of own.filter((other) => other.kind === "kitchen-run")) {
          const gap = Math.min(...fixture.ring.map((p) => boundaryDistance(p, run.ring)), ...run.ring.map((p) => boundaryDistance(p, fixture.ring)));
          if (gap < 1 - HAIR_M) blocked(`1.0 m to kitchen run "${run.id}" (${fixed(gap)[0]} m)`, `1,0 m Abstand zur Küchenzeile "${run.id}" (${fixed(gap)[1]} m)`);
        }
      }
    }
  }
}

function flightsOf(storeys: readonly Storey[], levels: ReadonlyMap<string, Level>, stairs: readonly Stair[], add: Add): Flight[] {
  unique(stairs, "building.stairs", add);
  const flights: Flight[] = [];
  stairs.forEach((stair, index) => {
    const path = `building.stairs[${index}]`;
    let known = true;
    for (const end of [stair.from, stair.to]) {
      const storey = storeys.find((item) => item.id === end.storey);
      if (storey === undefined || (storey.layout !== undefined && !storey.layout.rooms.some((room) => room.id === end.room))) {
        add(path, "house-layout-reference", `Stair "${stair.id}" names the room "${end.room}" of storey "${end.storey}", which the building does not have.`, `Treppe "${stair.id}" nennt den Raum "${end.room}" im Geschoss "${end.storey}", den das Gebäude nicht hat.`);
        known = false;
      }
    }
    const ring = oriented(stair.outline.map(point));
    const well = oriented(stair.well.map(point));
    if (!isOutline(ring) || !isOutline(well)) return add(path, "house-stair", `Stair "${stair.id}" needs a simple polygon with an area as outline and as well.`, `Treppe "${stair.id}" braucht als Umriss und als Deckenöffnung ein einfaches Polygon mit Fläche.`);
    if (!known) return;
    flights.push({ stair, ring, well });
    const from = storeys.find((item) => item.id === stair.from.storey)!;
    const to = storeys.find((item) => item.id === stair.to.storey)!;
    const rise = to.floorLevelM - from.floorLevelM;
    const { riseM, goingM, risers, widthM } = stair;
    const fail = (en: string, de: string, measured: number): void => add(path, "house-stair", `Stair "${stair.id}" ${en}.`, `Treppe "${stair.id}" ${de}.`, { measured });
    if (riseM > 0.18 + 1e-4) fail(`rises ${fixed(riseM, 3)[0]} m per step; at most 0.18 m`, `steigt ${fixed(riseM, 3)[1]} m je Stufe; höchstens 0,18 m`, riseM);
    if (goingM < 0.26 - 1e-4) fail(`has a going of ${fixed(goingM, 3)[0]} m; at least 0.26 m`, `hat ${fixed(goingM, 3)[1]} m Auftritt; mindestens 0,26 m`, goingM);
    const stride = 2 * riseM + goingM;
    if (stride < 0.6 - 1e-4 || stride > 0.65 + 1e-4) fail(`has 2R + G = ${fixed(stride, 3)[0]} m; 0.60 to 0.65 m`, `hat 2S + A = ${fixed(stride, 3)[1]} m; 0,60 bis 0,65 m`, stride);
    if (Math.abs(risers * riseM - rise) > 0.005 + 1e-9) fail(`climbs ${fixed(risers * riseM, 3)[0]} m (${risers} × ${fixed(riseM, 4)[0]}), the storeys lie ${fixed(rise, 3)[0]} m apart`, `überwindet ${fixed(risers * riseM, 3)[1]} m (${risers} × ${fixed(riseM, 4)[1]}), die Geschosse liegen ${fixed(rise, 3)[1]} m auseinander`, risers * riseM);
    if (widthM < 0.9 - 1e-4) fail(`is ${fixed(widthM)[0]} m wide; at least 0.9 m`, `ist ${fixed(widthM)[1]} m breit; mindestens 0,9 m`, widthM);
    const clear = inscribedDiameter(ring);
    if (clear < widthM - 0.01) fail(`states ${fixed(widthM)[0]} m width, its outline offers ${fixed(clear)[0]} m`, `nennt ${fixed(widthM)[1]} m Breite, ihr Umriss bietet ${fixed(clear)[1]} m`, clear);
    const treads = (risers - 1) * goingM * widthM;
    if (areaOf(ring) < treads - 0.05) fail(`has an outline of ${fixed(areaOf(ring))[0]} m², its treads alone cover ${fixed(treads)[0]} m²`, `hat einen Umriss von ${fixed(areaOf(ring))[1]} m², allein die Stufen belegen ${fixed(treads)[1]} m²`, areaOf(ring));
    const low = Math.max(0, risers - 1 - Math.max(0, Math.floor((from.heightM - HEADROOM_M) / riseM + 1e-9)));
    const open = overlapArea(well, ring);
    const needed = low * goingM * widthM;
    if (open < needed - 0.05) fail(`lacks headroom: its well opens ${fixed(open)[0]} m² over the stair, ${HEADROOM_M} m headroom needs ${fixed(needed)[0]} m²`, `hat zu wenig Kopffreiheit: die Deckenöffnung gibt ${fixed(open)[1]} m² über der Treppe frei, ${HEADROOM_M} m brauchen ${fixed(needed)[1]} m²`, open);
    for (const [end, hole, name, de] of [[stair.from, ring, "foot", "Antritt"], [stair.to, well, "head", "Austritt"]] as const) {
      const level = levels.get(end.storey);
      const room = level?.rooms.get(end.room);
      if (level === undefined || room === undefined) continue;
      const landing = edges(ring).some((side) => {
        const length = distance(side.a, side.b);
        if (length < widthM - 0.05 || length > 2 * widthM + 0.35) return false;
        return [0, (length - widthM) / 2, length - widthM].some((at) => {
          const zone = zoneBefore(side, widthM, at, at + widthM);
          return outsideArea(zone, room.ring) <= 0.03 && overlapArea(zone, hole) <= 0.02 && level.fixtures.every((fixture) => overlapArea(zone, fixture.ring) <= 0.01);
        });
      });
      if (!landing) fail(`has no clear ${fixed(widthM)[0]} × ${fixed(widthM)[0]} m landing at its ${name} in room "${room.id}" of storey "${end.storey}"`, `hat am ${de} keine freie Fläche von ${fixed(widthM)[1]} × ${fixed(widthM)[1]} m im Raum "${room.id}" des Geschosses "${end.storey}"`, widthM);
    }
  });
  for (const lower of flights) {
    for (const upper of flights) {
      if (lower.stair.to.storey !== upper.stair.from.storey) continue;
      const shared = overlapArea(lower.ring, upper.ring) / Math.min(areaOf(lower.ring), areaOf(upper.ring));
      if (shared < 0.5) add("building.stairs", "house-stair", `Stairs "${lower.stair.id}" and "${upper.stair.id}" do not stand above each other (${fixed(shared * 100, 0)[0]} % overlap); one stair core serves all storeys.`, `Die Treppen "${lower.stair.id}" und "${upper.stair.id}" liegen nicht übereinander (${fixed(shared * 100, 0)[1]} % Überdeckung); ein Treppenkern erschliesst alle Geschosse.`, { measured: shared });
    }
  }
  return flights;
}

/** 🚶️ The rooms of a house reached from outside through doors, passages, sliding doors and stairs: `all` by any way, `free` without crossing a bedroom, guest room, bathroom or wc (except into its own ensuite rooms, loggias and terraces). Keys are `storey/room`. */
export function reachedRooms(levels: readonly Level[], stairs: readonly Stair[]): { readonly all: ReadonlySet<string>; readonly free: ReadonlySet<string> } {
  const rooms = new Map<string, Room>();
  const links = new Map<string, string[]>();
  const link = (a: string, b: string): void => void (links.set(a, [...(links.get(a) ?? []), b]), links.set(b, [...(links.get(b) ?? []), a]));
  const entries = levels.filter((level) => [...level.rooms.values()].some((room) => room.use === "entrance" || room.use === "garage"));
  const lowest = levels.find((level) => !level.storey.belowGrade);
  const doors = entries.length > 0 ? entries : lowest === undefined ? [] : [lowest];
  for (const level of levels) {
    for (const room of level.rooms.values()) rooms.set(node(level.storey.id, room.id), room);
    for (const { between } of level.openings.filter(passable)) {
      const [a, b] = between.map((side) => (side === OUTSIDE ? OUTSIDE : node(level.storey.id, side)));
      if ((a === OUTSIDE || b === OUTSIDE) && !doors.includes(level)) continue;
      link(a!, b!);
    }
  }
  for (const stair of stairs) link(node(stair.from.storey, stair.from.room), node(stair.to.storey, stair.to.room));
  const walk = (restricted: boolean): Set<string> => {
    const found = new Set<string>();
    const seen = new Set<string>();
    const queue: (readonly [string, string])[] = [[OUTSIDE, ""]];
    while (queue.length > 0) {
      const [at, owner] = queue.pop()!;
      const room = rooms.get(at);
      const bound = !restricted || room === undefined ? "" : owner !== "" ? owner : PRIVATE_USES.includes(room.use) ? `${at.split("/")[0]}/${room.ensuiteOf ?? room.id}` : "";
      for (const next of links.get(at) ?? []) {
        const target = rooms.get(next);
        if (target === undefined) continue;
        if (bound !== "" && !OPEN_AIR.includes(target.use) && !(target.ensuiteOf !== undefined && bound === `${next.split("/")[0]}/${target.ensuiteOf}`)) continue;
        const state = `${next} ${bound}`;
        if (seen.has(state)) continue;
        seen.add(state);
        found.add(next);
        queue.push([next, bound]);
      }
    }
    return found;
  };
  return { all: walk(false), free: walk(true) };
}

function houseRules(levels: readonly Level[], stairs: readonly Stair[], add: Add): void {
  const { all, free } = reachedRooms(levels, stairs);
  const usable: { readonly level: Level; readonly room: Room }[] = levels.flatMap((level) => [...level.rooms.values()].map((room) => ({ level, room })));
  for (const { level, room } of usable) {
    const key = node(level.storey.id, room.id);
    if (!all.has(key)) add(`${level.path}.rooms`, "house-room-unreachable", `Room "${room.id}" of storey "${level.storey.id}" is not reached from outside through doors, passages and stairs.`, `Raum "${room.id}" im Geschoss "${level.storey.id}" ist von aussen über Türen, Durchgänge und Treppen nicht erreichbar.`);
    else if (!free.has(key)) add(`${level.path}.rooms`, "house-room-through", `Room "${room.id}" of storey "${level.storey.id}" is reached only through a bedroom, guest room, bathroom or wc that it is no ensuite of.`, `Raum "${room.id}" im Geschoss "${level.storey.id}" ist nur durch ein Schlafzimmer, Gästezimmer, Bad oder WC erreichbar, zu dem er nicht als Ensuite gehört.`);
  }
  const shared = (level: Level, ...uses: string[]): boolean => [...level.rooms.values()].some((room) => uses.includes(room.use) && free.has(node(level.storey.id, room.id)));
  for (const level of levels) {
    if (![...level.rooms.values()].some((room) => room.use === "bedroom" || room.use === "guest")) continue;
    const bath = [...level.rooms.values()].some((room) => room.use === "bathroom" && room.ensuiteOf === undefined && free.has(node(level.storey.id, room.id)));
    if (!bath) add(`${level.path}.rooms`, "house-bathroom-access", `Storey "${level.storey.id}" has bedrooms but no bathroom reached from circulation without crossing a bedroom.`, `Geschoss "${level.storey.id}" hat Schlafzimmer, aber kein Bad, das von der Erschliessung ohne Durchqueren eines Schlafzimmers erreichbar ist.`);
  }
  const day = levels.filter((level) => [...level.rooms.values()].some((room) => room.use === "entrance" || room.use === "living" || room.use === "open-plan"));
  if (day.length > 0 && !day.some((level) => shared(level, "wc", "bathroom"))) add("building.storeys", "house-bathroom-access", "Neither the entrance nor the living storey has a wc or bathroom reached without crossing a bedroom.", "Weder das Eingangs- noch das Wohngeschoss hat ein WC oder Bad, das ohne Durchqueren eines Schlafzimmers erreichbar ist.");
  const counted = usable.filter(({ level, room }) => !level.storey.belowGrade && !OPEN_AIR.includes(room.use) && room.use !== "garage");
  const net = counted.reduce((sum, { room }) => sum + areaOf(room.ring), 0);
  const circulation = counted.filter(({ room }) => CIRCULATION_USES.includes(room.use)).reduce((sum, { room }) => sum + areaOf(room.ring), 0);
  if (net > 0 && circulation / net > CIRCULATION_SHARE + 1e-9) add("building.storeys", "house-circulation-share", `Entrance, corridors and galleries take ${fixed(circulation)[0]} of ${fixed(net)[0]} m² (${fixed((100 * circulation) / net, 1)[0]} %); at most 25 %.`, `Eingang, Flure und Galerien belegen ${fixed(circulation)[1]} von ${fixed(net)[1]} m² (${fixed((100 * circulation) / net, 1)[1]} %); höchstens 25 %.`, { measured: circulation / net });
}

/** 🌞️ The daylight zones of one storey: rooms joined by a passage of at least half their shared edge count together; `glazedM2` is the glazed area (length × height above the sill) of the zone to outside, loggias and terraces. */
export function daylightZones(level: Level): readonly { readonly rooms: readonly Room[]; readonly floorM2: number; readonly glazedM2: number }[] {
  const rooms = [...level.rooms.values()].filter((room) => !OPEN_AIR.includes(room.use));
  const zone = new Map(rooms.map((room) => [room.id, room.id] as const));
  const root = (id: string): string => (zone.get(id) === id ? id : root(zone.get(id)!));
  for (const opening of level.openings.filter((item) => item.kind === "passage")) {
    const [a, b] = opening.between.map((side) => rooms.find((room) => room.id === side));
    if (a === undefined || b === undefined) continue;
    if (distance(opening.segment.a, opening.segment.b) >= 0.5 * sharedLength(a.ring, b.ring, ZONE_WALL_M) - HAIR_M) zone.set(root(a.id), root(b.id));
  }
  const open = (side: string): boolean => side === OUTSIDE || OPEN_AIR.includes(level.rooms.get(side)?.use ?? "");
  return [...new Set(rooms.map((room) => root(room.id)))].map((id) => {
    const members = rooms.filter((room) => root(room.id) === id);
    const glazed = level.openings.filter((opening) => {
      const [a, b] = opening.between;
      const out = members.some((room) => (room.id === a && open(b)) || (room.id === b && open(a)));
      return out && (opening.kind === "window" || opening.kind === "sliding" || (opening.kind === "door" && !opening.between.includes(OUTSIDE)));
    });
    return { rooms: members, floorM2: members.reduce((sum, room) => sum + areaOf(room.ring), 0), glazedM2: glazed.reduce((sum, item) => sum + distance(item.segment.a, item.segment.b) * Math.max(0, clearHeight(item)), 0) };
  });
}

function daylightRules(level: Level, add: Add): void {
  for (const { rooms, floorM2, glazedM2 } of daylightZones(level)) {
    if (!rooms.some((room) => DAYLIGHT_USES.includes(room.use)) || glazedM2 >= floorM2 * DAYLIGHT_SHARE - 0.005) continue;
    const names = rooms.map((room) => `"${room.id}"`).join(", ");
    add(`${level.path}.openings`, "house-room-daylight", `${rooms.length > 1 ? "Zone" : "Room"} ${names} has ${fixed(glazedM2)[0]} m² of glazing for ${fixed(floorM2)[0]} m² of floor; at least ${fixed(floorM2 * DAYLIGHT_SHARE)[0]} m².`, `${rooms.length > 1 ? "Zone" : "Raum"} ${names} hat ${fixed(glazedM2)[1]} m² Verglasung für ${fixed(floorM2)[1]} m² Boden; mindestens ${fixed(floorM2 * DAYLIGHT_SHARE)[1]} m².`, { measured: glazedM2, minimum: floorM2 * DAYLIGHT_SHARE });
  }
}

const AREA_TEXT = { en: /(\d+(?:\.\d+)?)\s*m²$/, de: /(\d+(?:,\d+)?)\s*m²$/ } as const;

function drawingRules(asset: Asset, levels: readonly Level[], add: Add): void {
  for (const denominator of [50, 100] as const) {
    const representation = asset.representations?.[`${denominator}`];
    if (representation?.status !== "authored") continue;
    (representation.drawings ?? []).forEach((drawing, index) => {
      const level = drawing.kind === "floor-plan" ? levels.find((item) => item.storey.id === drawing.storey) : undefined;
      if (level === undefined) return;
      const texts = drawing.geometry.filter((shape): shape is DrawingText => shape.kind === "text");
      const path = `representations.${denominator}.drawings[${index}]`;
      for (const room of level.rooms.values()) {
        const within = (text: DrawingText): boolean => inside({ x: text.x, y: text.y } as Point, room.ring);
        const titled = (text: DrawingText, language: keyof Text): boolean => text.text[language].replace(AREA_TEXT[language], "").trim() === room.title[language];
        const names = texts.filter((text) => titled(text, "en") && titled(text, "de"));
        const fail = (en: string, de: string): void => add(path, "house-layout-drawing", `Floor plan "${drawing.id}" (1:${denominator}) ${en}.`, `Grundriss "${drawing.id}" (1:${denominator}) ${de}.`, { denominator });
        if (!names.some(within)) fail(`${names.length === 0 ? "lacks the title" : "prints outside the room the title"} "${room.title.en}" / "${room.title.de}" of room "${room.id}"`, `${names.length === 0 ? "enthält den Titel nicht" : "druckt ausserhalb des Raums den Titel"} "${room.title.de}" / "${room.title.en}" des Raums "${room.id}"`);
        const printed = (text: DrawingText, language: keyof Text): number => Number(AREA_TEXT[language].exec(text.text[language])?.[1]?.replace(",", ".") ?? NaN);
        const matches = (text: DrawingText): boolean => (["en", "de"] as const).every((language) => Math.abs(printed(text, language) - room.areaM2) <= AREA_TOLERANCE_M2 + 1e-9);
        if (!texts.some((text) => matches(text) && within(text))) {
          const found = texts.filter((text) => within(text) && !Number.isNaN(printed(text, "en"))).map((text) => text.text.en);
          fail(`prints no area ${fixed(room.areaM2, 1)[0]} m² inside room "${room.id}"${found.length > 0 ? ` (it prints ${found.join(", ")})` : ""}`, `druckt im Raum "${room.id}" keine Fläche ${fixed(room.areaM2, 1)[1]} m²${found.length > 0 ? ` (dort steht ${found.join(", ")})` : ""}`);
        }
      }
    });
  }
}

/** 🗺️ Every layout finding of a house; `required` switches `house-layout-required` on. */
export function layoutIssues(asset: Asset, required: boolean = LAYOUT_REQUIRED): readonly Issue[] {
  const out: Issue[] = [];
  const add: Add = (path, code, en, de, data) => void out.push({ path, code, message: { en, de }, ...(data === undefined ? {} : { data }) });
  const building = asset.building;
  if (asset.category !== "houses" || building === undefined) return out;
  const storeys = building.storeys;
  const stairs = building.stairs ?? [];
  if (required) {
    storeys.forEach((storey, index) => {
      if (storey.layout === undefined) add(`building.storeys[${index}]`, "house-layout-required", `Storey "${storey.id}" has no layout.`, `Geschoss "${storey.id}" hat keinen Grundriss-Block (layout).`);
    });
    const joined = new Set(storeys.slice(0, 1).map((storey) => storey.id));
    for (let grown = true; grown; ) {
      grown = false;
      for (const { from, to } of stairs) {
        if (joined.has(from.storey) === joined.has(to.storey)) continue;
        joined.add(from.storey).add(to.storey);
        grown = true;
      }
    }
    for (const storey of storeys) if (!joined.has(storey.id)) add("building.stairs", "house-layout-required", `No stair joins storey "${storey.id}" with "${storeys[0]!.id}".`, `Keine Treppe verbindet das Geschoss "${storey.id}" mit "${storeys[0]!.id}".`);
  }
  const levels = storeys.flatMap((storey, index) => levelOf(storey, index, add) ?? []);
  if (levels.length === 0) return out;
  const byStorey = new Map(levels.map((level) => [level.storey.id, level] as const));
  const flights = flightsOf(storeys, byStorey, stairs, add);
  for (const level of levels) {
    roomRules(level, add);
    openingRules(level, add);
    heightRules(level, add);
    swingRules(level, flights, add);
    furnishingRules(level, flights, add);
    daylightRules(level, add);
  }
  if (levels.length === storeys.length) houseRules(levels, flights.map((flight) => flight.stair), add);
  drawingRules(asset, levels, add);
  return out;
}

const rounded = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;

/** 🧾️ The measured numbers the layout rules judge, as far as the references of a house resolve: room areas and widest clear widths, overlaps, the rooms reached at all and without crossing a private room, daylight zones, the circulation share and what each door sweeps outside its room and over furniture. */
export function layoutMeasures(asset: Asset) {
  const storeys = asset.building?.storeys ?? [];
  const levels = storeys.flatMap((storey, index) => levelOf(storey, index, () => {}) ?? []);
  const rooms = levels.flatMap((level) => [...level.rooms.values()].map((room) => ({ level, room, key: node(level.storey.id, room.id) })));
  const reached = reachedRooms(levels, asset.building?.stairs ?? []);
  const counted = rooms.filter(({ level, room }) => !level.storey.belowGrade && !OPEN_AIR.includes(room.use) && room.use !== "garage");
  const sum = (items: typeof rooms): number => items.reduce((total, { room }) => total + areaOf(room.ring), 0);
  return {
    rooms: rooms.map(({ room, key }) => ({ room: key, areaM2: rounded(areaOf(room.ring), 3), widthM: rounded(inscribedDiameter(room.ring), 1) })),
    overlaps: rooms.flatMap(({ level, room, key }, i) => rooms.slice(i + 1).flatMap((other) => (other.level === level && overlapArea(room.ring, other.room.ring) > OVERLAP_M2 ? [{ rooms: [key, other.key], areaM2: rounded(overlapArea(room.ring, other.room.ring), 3) }] : []))),
    reached: [...reached.all].sort(),
    free: [...reached.free].sort(),
    zones: levels.flatMap((level) => daylightZones(level).map((zone) => ({ rooms: zone.rooms.map((room) => node(level.storey.id, room.id)).sort(), floorM2: rounded(zone.floorM2, 2), glazedM2: rounded(zone.glazedM2, 2) }))).sort((a, b) => a.rooms[0]!.localeCompare(b.rooms[0]!)),
    circulationShare: rounded(sum(counted.filter(({ room }) => CIRCULATION_USES.includes(room.use))) / sum(counted), 4),
    heights: levels.flatMap((level) => level.openings.filter((opening) => misheight(opening, level.storey)).map((opening) => ({ opening: node(level.storey.id, opening.id), clearM: rounded(clearHeight(opening), 3), headM: opening.headM }))),
    sweeps: levels.flatMap((level) => level.openings.flatMap((opening) => {
      const swept = opening.kind === "door" ? doorSweep(level, opening) : undefined;
      if (swept?.room === undefined) return [];
      const own = level.fixtures.filter((fixture) => fixture.room === swept.room!.id);
      return [{ door: node(level.storey.id, opening.id), outsideRoomM2: rounded(outsideArea(swept.sector, swept.room.ring), 2), onFixturesM2: rounded(own.reduce((total, fixture) => total + overlapArea(swept.sector, fixture.ring), 0), 2) }];
    })),
  };
}
