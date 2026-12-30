/** 🖼️ Draws sheets of the world outline with sharp: `node draw.cjs [--sheet world,europe,…|all] [--box lon0,lat0,lon1,lat1 --name n] [--width 1600] [--world file] [--old] [--labels] [--plain]`.
 *
 * Regional sheets are equirectangular with the true scale at the middle latitude, the Arctic sheet is polar stereographic.
 * `--old` lays the catalog outline in red over the draft, `--labels` names the known points, `--plain` leaves out points and stations.
 */
const fs = require("node:fs");
const path = require("node:path");
const ROOT = path.resolve(__dirname, "../../../../../../../../..");
const sharp = require(path.join(ROOT, "node_modules/sharp"));
const STAFFAGE = path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage");
const GENERATED = path.resolve(__dirname, "../../🗑️generated/cartographer");
const SHEETS = {
  world: { box: [-180, -90, 180, 90], grid: 30 },
  europe: { box: [-25, 34, 45, 72], grid: 5 },
  "east-asia": { box: [98, 17, 150, 56], grid: 5 },
  "north-america": { box: [-170, 6, -50, 74], grid: 10 },
  arctic: { polar: 57, grid: 10 },
  "south-east-asia": { box: [92, -12, 155, 22], grid: 5 },
  "south-america": { box: [-93, -57, -33, 14], grid: 10 },
  africa: { box: [-27, -36, 60, 38], grid: 10 },
  "south-asia": { box: [30, 4, 100, 46], grid: 5 },
  siberia: { box: [45, 44, 180, 78], grid: 10 },
  oceania: { box: [110, -48, 180, 0], grid: 10 },
  antarctic: { polar: -58, grid: 10 },
  caribbean: { box: [-100, 6, -58, 32], grid: 5 },
  mediterranean: { box: [-11, 30, 37, 47], grid: 5 },
  "north-europe": { box: [-12, 49, 32, 72], grid: 5 },
};
const args = process.argv.slice(2);
const arg = (name, fallback) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1] : fallback);
const flag = (name) => args.includes(`--${name}`);
const read = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const world = read(arg("world", path.join(GENERATED, "world.json")));
const old = flag("old") ? read(path.join(STAFFAGE, "🗂️catalog/🗺️world/🔣️.json")) : undefined;
const stations = flag("plain") ? [] : read(path.join(STAFFAGE, "🗂️catalog/🌍️climate/🔣️.json")).stations;
const pointsFile = path.join(STAFFAGE, "🧫️fixtures/🗺️world/🔣️.json");
const known = flag("plain") || !fs.existsSync(pointsFile) ? [] : read(pointsFile).points;
const width = Number(arg("width", 1600));

function projector(sheet) {
  if (sheet.polar !== undefined) {
    const sign = Math.sign(sheet.polar);
    const reach = Math.tan(((90 - Math.abs(sheet.polar)) * Math.PI) / 360);
    const project = ([lon, lat]) => {
      const r = (Math.tan(((90 - sign * lat) * Math.PI) / 360) / reach) * (width / 2);
      const a = (lon * Math.PI) / 180;
      return [width / 2 + r * Math.sin(a), width / 2 + sign * r * Math.cos(a)];
    };
    return { project, height: width, visible: ([, lat]) => sign * lat > Math.abs(sheet.polar) - 12 };
  }
  const [lon0, lat0, lon1, lat1] = sheet.box;
  const squeeze = lon1 - lon0 >= 360 ? 1 : Math.cos((((lat0 + lat1) / 2) * Math.PI) / 180);
  const k = width / ((lon1 - lon0) * squeeze);
  return { project: ([lon, lat]) => [(lon - lon0) * squeeze * k, (lat1 - lat) * k], height: Math.round((lat1 - lat0) * k), visible: () => true };
}

function draw(name, sheet) {
  const { project, height, visible } = projector(sheet);
  const d = (rings) => rings.filter((ring) => ring.some(visible)).map((ring) => "M" + ring.map((p) => project(p).map((v) => v.toFixed(1)).join(",")).join("L") + "Z").join("");
  const lines = [];
  const [lon0, lat0, lon1, lat1] = sheet.box ?? [-180, sheet.polar > 0 ? sheet.polar : -90, 180, sheet.polar > 0 ? 90 : sheet.polar];
  const steps = (a, b, n = 60) => Array.from({ length: n + 1 }, (_, i) => a + ((b - a) * i) / n);
  for (let lon = Math.ceil(lon0 / sheet.grid) * sheet.grid; lon <= lon1; lon += sheet.grid) {
    lines.push(`<path d="M${steps(lat0, lat1).map((lat) => project([lon, lat]).map((v) => v.toFixed(1)).join(",")).join("L")}" class="g"/>`);
    const [x, y] = project([lon, sheet.polar === undefined ? lat1 : sheet.polar + Math.sign(sheet.polar) * 3]);
    lines.push(`<text x="${x + 3}" y="${y + 12}" class="t">${lon}</text>`);
  }
  for (let lat = Math.ceil(lat0 / sheet.grid) * sheet.grid; lat <= lat1; lat += sheet.grid) {
    lines.push(`<path d="M${steps(lon0, lon1, 180).map((lon) => project([lon, lat]).map((v) => v.toFixed(1)).join(",")).join("L")}" class="g"/>`);
    const [x, y] = project([sheet.polar === undefined ? lon0 : 0, lat]);
    lines.push(`<text x="${x + 3}" y="${y - 3}" class="t">${lat}</text>`);
  }
  const inside = (p) => visible(p) && (sheet.polar !== undefined || (p[0] >= lon0 && p[0] <= lon1 && p[1] >= lat0 && p[1] <= lat1));
  const dots = [];
  for (const s of stations) if (inside(s.at)) dots.push(`<circle cx="${project(s.at)[0].toFixed(1)}" cy="${project(s.at)[1].toFixed(1)}" r="2.2" fill="#c22"/>`);
  for (const p of known)
    if (inside(p.at)) {
      const [x, y] = project(p.at);
      dots.push(`<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="1.8" fill="${p.land ? "#1a6b2a" : "#1d4fbf"}"/>`);
      if (flag("labels")) dots.push(`<text x="${x + 3}" y="${y + 3}" class="n">${p.id}</text>`);
    }
  const stroke = Number(arg("stroke", 0.7));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><style>.g{fill:none;stroke:#9fb3bd;stroke-width:0.4}.t{font:9px sans-serif;fill:#6b7f89}.n{font:8px sans-serif;fill:#333}</style><rect width="100%" height="100%" fill="#dce8ee"/><path d="${d(world.land)}" fill="#f4f0e3" stroke="#4d5d63" stroke-width="${stroke}" stroke-linejoin="round"/><path d="${d(world.lakes)}" fill="#dce8ee" stroke="#4d5d63" stroke-width="${stroke * 0.8}" stroke-linejoin="round"/>${old ? `<path d="${d(old.land.concat(old.lakes))}" fill="none" stroke="#e33" stroke-width="0.5"/>` : ""}${lines.join("")}${dots.join("")}</svg>`;
  const file = path.join(GENERATED, `${arg("name", name)}.png`);
  return sharp(Buffer.from(svg)).png().toFile(file).then(() => console.log(file));
}

(async () => {
  fs.mkdirSync(GENERATED, { recursive: true });
  if (arg("box")) return draw(arg("name", "box"), { box: arg("box").split(",").map(Number), grid: Number(arg("grid", 5)) });
  const wanted = arg("sheet", "world") === "all" ? ["world", "europe", "east-asia", "north-america", "arctic"] : arg("sheet", "world").split(",");
  for (const name of wanted) await draw(name, SHEETS[name]);
})();
