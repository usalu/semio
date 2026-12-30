const fs = require("fs");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/📦️catalogue/🔣️.json", "utf8")).waitingPick;
const remaining = _.without(_.range(fixture.quantity), fixture.copy);
if (remaining.includes(fixture.copy) || `${fixture.quantity - remaining.length}/${fixture.quantity}` !== fixture.expectedPlaced) throw Error("waiting copy oracle mismatch");
console.log("waiting copy oracle passed");
