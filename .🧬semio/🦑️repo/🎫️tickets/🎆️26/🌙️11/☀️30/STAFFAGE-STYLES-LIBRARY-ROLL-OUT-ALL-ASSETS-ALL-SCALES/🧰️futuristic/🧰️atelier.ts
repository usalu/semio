/** 🛸️ Writes the handcrafted futuristic renditions of the roll-out into the catalog: `sh ./🧰️run.sh ./🧰️atelier.ts <slug> [scale…]`. Each asset is one hand-written file `./<slug>.ts`. */
import type { Scale } from "./🧰️board.ts";

const [slug, ...wanted] = process.argv.slice(2);
const scales = (wanted.length === 0 ? [50, 100, 200, 500] : wanted.map(Number)) as Scale[];
const module = await import(`./${slug}.ts`);
const draw = Object.values(module).find((value) => typeof value === "function") as (scales: readonly Scale[]) => void;
draw(scales);
