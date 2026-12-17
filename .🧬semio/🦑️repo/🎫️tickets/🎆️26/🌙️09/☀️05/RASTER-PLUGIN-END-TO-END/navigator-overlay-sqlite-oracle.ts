import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🧲️marquee-and-navigator-laws/navigator-overlay.json";
const { navigator: n, composite: c, rect } = JSON.parse(readFileSync(path, "utf8"));
const db = new Database(":memory:");
const row = db.query(`SELECT (?1 - ?3 / (2 * ?5) - ?6) * ?8 + ?9 / 2 AS x,
 (?2 - ?4 / (2 * ?5) - ?7) * ?8 + ?10 / 2 AS y,
 ?3 / ?5 * ?8 AS width, ?4 / ?5 * ?8 AS height`).get(c.x, c.y, c.width, c.height, c.zoom, n.x, n.y, n.zoom, n.width, n.height) as { x: number; y: number; width: number; height: number };
const actual = [row.x, row.y, row.width, row.height];
if (JSON.stringify(actual) !== JSON.stringify(rect)) throw Error(`SQLite overlay ${actual} differs from fixture ${rect}`);
db.close();
console.log(JSON.stringify(actual));
