import { MathUtils } from "three";
import { readFileSync, writeFileSync } from "node:fs";

const path = "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🏔️ascii-grid/🔣️wide.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
fixture.expectedMillimetres = Array.from({ length: 129 }, (_, index) => Math.round(MathUtils.lerp(0, (fixture.columns - 1) * 1000, index / 128)));
writeFileSync(path, JSON.stringify(fixture, null, 2) + "\n");
