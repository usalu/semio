/** 🧱️ Where the straight walls of an exported IFC file stand, in the coordinates of their building and in metres: what an acceptance script needs from a component that offers no JSON export. Read from the file alone:
 * the unit assignment, the site's reference elevation, the placement chains of building, storey and wall, the 'Axis' polyline of each wall and its tag, which is the wall's id in the model. */
const PREFIX = { $: 1, ".MILLI.": 0.001, ".CENTI.": 0.01, ".DECI.": 0.1 };

/** 🔤️ The instances of a STEP file by number: `{ type, args }`, references as `{ ref }`, strings and enumerations as strings, numbers as numbers. */
export function instances(text) {
  const found = new Map();
  for (const [, id, type, body] of text.matchAll(/^#(\d+)\s*=\s*([A-Z0-9_]+)\s*\(((?:'(?:[^']|'')*'|[^;'])*)\);/gmu)) found.set(Number(id), { type, args: list(body.match(/'(?:[^']|'')*'|[(),]|[^'(),]+/gu) ?? []) });
  return found;
}
function list(tokens) {
  const out = [];
  let typed = null;
  while (tokens.length) {
    const token = tokens.shift().trim();
    if (token === ")") break;
    if (token === "," || token === "") continue;
    if (token === "(") { const inner = list(tokens); out.push(typed ? inner[0] : inner); typed = null; }
    else if (token.startsWith("'")) out.push(token.slice(1, -1).replace(/''/gu, "'"));
    else if (token.startsWith("#")) out.push({ ref: Number(token.slice(1)) });
    else if (/^[-+]?\d/u.test(token)) out.push(Number(token));
    else if (/^[A-Z]/u.test(token)) typed = token;
    else out.push(token);
  }
  return out;
}

/** 🏠️ `{ siteElevation, buildings, storeys, walls }` by model id; a wall without a straight 'Axis' polyline is listed with `axis: null`. */
export function readHouse(text) {
  const all = instances(text), of = (value) => (value?.ref === undefined ? undefined : all.get(value.ref)), typed = (...types) => [...all].filter(([, one]) => types.includes(one.type));
  const length = typed("IFCSIUNIT").map(([, one]) => one.args).find((args) => args[1] === ".LENGTHUNIT.");
  if (!length || !(length[2] in PREFIX)) throw new Error("the file states no metric length unit");
  const unit = PREFIX[length[2]];
  const place = (value) => {
    const local = of(value);
    if (!local) return { x: 0, y: 0, z: 0, angle: 0 };
    const parent = place(local.args[0]), axis = of(local.args[1]).args, point = of(axis[0]).args[0], along = of(axis[2])?.args[0] ?? [1, 0];
    const [x, y] = turn(parent.angle, [point[0] * unit, point[1] * unit]);
    return { x: parent.x + x, y: parent.y + y, z: parent.z + (point[2] ?? 0) * unit, angle: parent.angle + Math.atan2(along[1], along[0]) };
  };
  const wholes = new Map(typed("IFCRELAGGREGATES").flatMap(([, one]) => one.args[5].map((part) => [part.ref, one.args[4].ref])));
  const holders = new Map(typed("IFCRELCONTAINEDINSPATIALSTRUCTURE").flatMap(([, one]) => one.args[4].map((part) => [part.ref, one.args[5].ref])));
  const tag = (id) => all.get(id)?.args[4];
  const buildings = Object.fromEntries(typed("IFCBUILDING").map(([, one]) => { const at = place(one.args[5]); return [one.args[4], { origin: { x: at.x, y: at.y }, rotation: at.angle, elevation: at.z }]; }));
  const storeys = Object.fromEntries(typed("IFCBUILDINGSTOREY").map(([id, one]) => [one.args[4], { building: tag(wholes.get(id)), elevation: place(one.args[5]).z - (buildings[tag(wholes.get(id))]?.elevation ?? 0) }]));
  const walls = Object.fromEntries(typed("IFCWALL", "IFCWALLSTANDARDCASE").map(([id, one]) => {
    const storey = tag(holders.get(id)), building = buildings[storeys[storey]?.building], at = place(one.args[5]);
    const curve = of(of(one.args[6])?.args[2].map(of).find((shape) => shape.args[1] === "Axis")?.args[3][0]);
    const axis = curve?.type === "IFCPOLYLINE" && building ? curve.args[0].map((point) => { const [x, y] = turn(at.angle, of(point).args[0].map((value) => value * unit)); return unplaced(building, [at.x + x, at.y + y]); }) : null;
    return [one.args[7], { storey, axis }];
  }));
  return { siteElevation: (typed("IFCSITE")[0]?.[1].args[11] ?? 0) * unit, buildings, storeys, walls };
}

const turn = (angle, [x, y]) => [x * Math.cos(angle) - y * Math.sin(angle), x * Math.sin(angle) + y * Math.cos(angle)];
/** 📍️ Building coordinates in the world's plan, and back; the rotation is in radians. */
export const placed = ({ origin, rotation }, point) => { const [x, y] = turn(rotation, point); return [origin.x + x, origin.y + y]; };
export const unplaced = ({ origin, rotation }, [x, y]) => turn(-rotation, [x - origin.x, y - origin.y]);
