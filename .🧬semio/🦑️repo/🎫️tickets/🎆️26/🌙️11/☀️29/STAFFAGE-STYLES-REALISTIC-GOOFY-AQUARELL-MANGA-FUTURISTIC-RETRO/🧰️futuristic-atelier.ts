/** 🛸️ Writes the hand-drawn futuristic renditions of the approval set into the catalog: `repo ./🧰️futuristic-atelier.ts [asset…]`. Each drawing lives in `🧰️futuristic-atelier/<asset>.ts`. */
import { appleTree } from "./🧰️futuristic-atelier/🌳️apple-tree.ts";
import { cityCar } from "./🧰️futuristic-atelier/🚗️city-car.ts";
import { standingAdult } from "./🧰️futuristic-atelier/🧍️standing-adult.ts";
import { domesticCat } from "./🧰️futuristic-atelier/🐈️domestic-cat.ts";
import { cafeChair } from "./🧰️futuristic-atelier/🪑️cafe-chair.ts";
import { streetLamp } from "./🧰️futuristic-atelier/💡️street-lamp.ts";

const drawings: Record<string, () => void> = { "standing-adult": standingAdult, "domestic-cat": domesticCat, "street-lamp": streetLamp, "cafe-chair": cafeChair, "city-car": cityCar, "apple-tree": appleTree };
const wanted = process.argv.slice(2);
for (const [name, draw] of Object.entries(drawings)) if (wanted.length === 0 || wanted.some((w) => name.includes(w))) draw();
