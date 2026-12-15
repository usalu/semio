import adapter from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🟦️.ts";
const r = await (adapter as any).scenarios["shards-cover-every-asset-once"].oracle();
console.log("PROBE", JSON.stringify(r.projection.failures).slice(0, 4000));
