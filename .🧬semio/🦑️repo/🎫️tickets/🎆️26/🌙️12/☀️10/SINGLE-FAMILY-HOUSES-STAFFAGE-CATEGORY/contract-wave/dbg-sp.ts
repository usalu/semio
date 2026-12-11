import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { catalog } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️three-views/🧰️.ts";
const asset = catalog(["leaning-person"]).find((a) => a.id === "leaning-person")!;
const state = evaluate(asset, { kind: "pose", pose: "leaning-shoulder-wall", timeS: 0 }, { kind: "scale", scale: { denominator: 50 } } as any);
const r = solveStructure(state);
console.log(Object.keys(r.members), JSON.stringify(r.members["chest-wall"]?.stations.map((s: any) => [s.s, s.axialN])).slice(0, 400));
