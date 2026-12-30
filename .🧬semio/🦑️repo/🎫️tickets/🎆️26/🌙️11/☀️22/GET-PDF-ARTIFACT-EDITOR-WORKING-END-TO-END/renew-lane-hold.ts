import {readLaneV1,renewLaneHoldV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
const [root,id]=process.argv.slice(2);
if(root===undefined||id===undefined)throw Error("Usage: renew-lane-hold.ts <unit cache root> <lane id>");
const renewed=renewLaneHoldV1(root,id,Date.now()),until=readLaneV1(root,id)?.holdUntilMs;
console.log(JSON.stringify({renewed,until:until===undefined?null:new Date(until).toString()}));
