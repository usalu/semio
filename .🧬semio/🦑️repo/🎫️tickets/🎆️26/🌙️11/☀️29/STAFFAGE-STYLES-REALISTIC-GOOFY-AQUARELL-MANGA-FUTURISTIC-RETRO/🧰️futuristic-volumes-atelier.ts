/** 🗿️ Writes the handcrafted futuristic volumes into the six rendition files: bun ./🧰️futuristic-volumes-atelier.ts [asset…]
 * @see ./🧑‍🎨️volume-modelling-brief.md
 */
import { cafeChair } from "./🧰️futuristic-volumes-atelier/🪑️cafe-chair.ts";
import { cityCar } from "./🧰️futuristic-volumes-atelier/🚗️city-car.ts";
import { standingAdult } from "./🧰️futuristic-volumes-atelier/🧍️standing-adult.ts";
import { domesticCat } from "./🧰️futuristic-volumes-atelier/🐈️domestic-cat.ts";
import { appleTree } from "./🧰️futuristic-volumes-atelier/🌳️apple-tree.ts";
import { streetLamp } from "./🧰️futuristic-volumes-atelier/💡️street-lamp.ts";

const all: Record<string, () => void> = { "street-lamp": streetLamp, "cafe-chair": cafeChair, "city-car": cityCar, "standing-adult": standingAdult, "domestic-cat": domesticCat, "apple-tree": appleTree };
const wanted = process.argv.slice(2);
for (const [name, model] of Object.entries(all)) if (wanted.length === 0 || wanted.includes(name)) model();
