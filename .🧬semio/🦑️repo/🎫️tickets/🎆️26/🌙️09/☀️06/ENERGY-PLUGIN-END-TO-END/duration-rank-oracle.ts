/** 📉️ Checks ranked duration values with an independent Lodash ordering. */
import {readFileSync} from "node:fs";
import orderBy from "lodash/orderBy.js";
const path = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/duration-rank.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
const ordered = orderBy(fixture.samples.flatMap(([, count, value]: [number,number,number]) => Array(count).fill(value)), [value => value], ["desc"]);
if (JSON.stringify(ordered) !== JSON.stringify(fixture.values)) throw new Error("duration order differs");
if (fixture.ticks.some(([index, label]: [number,string]) => label !== String(index + 1))) throw new Error("duration rank differs");
console.log("Duration ranks and tied values match Lodash ordering.");
