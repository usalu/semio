/** 🐞️ Prints solids of a draft season by id: `node debug.ts <asset> <scale> <id>…`. */
import { readFileSync } from "node:fs";
const [asset, scale, ...ids] = process.argv.slice(2);
const season = JSON.parse(readFileSync(`${import.meta.dirname}/../../🗑️generated/m10/${asset}.json`, "utf8")).season;
for (const part of season.parts) for (const solid of part.scales[scale!].body) if (ids.includes(solid.id)) console.log(JSON.stringify(solid));
