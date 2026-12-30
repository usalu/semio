/** 🏞️ Sample EU-DEM v1.1 at the authored concept sites using the public Open Topo Data API.
 *
 * @see https://www.opentopodata.org/datasets/eudem/
 */
const fs = require("node:fs/promises");
const path = require("node:path");
const Ajv2020 = require("ajv/dist/2020");
const assert = require("node:assert/strict");
const { setTimeout: delay } = require("node:timers/promises");

const folder = path.resolve("🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/");
const sitesPath = path.resolve(folder, "../🌍️context/🔣️.json");
const radiusM = 6371008.8;
const radians = Math.PI / 180;
const distancesM = [250, 750, 2000, 5000, 12000, 30000];
const sectors = 16;

function pointAt(latitude, longitude, bearing, distanceM) {
  const phi = latitude * radians;
  const angle = bearing * radians;
  const arc = distanceM / radiusM;
  const targetPhi = Math.asin(Math.sin(phi) * Math.cos(arc) + Math.cos(phi) * Math.sin(arc) * Math.cos(angle));
  const targetLambda = longitude * radians + Math.atan2(Math.sin(angle) * Math.sin(arc) * Math.cos(phi), Math.cos(arc) - Math.sin(phi) * Math.sin(targetPhi));
  return [targetPhi / radians, ((targetLambda / radians + 540) % 360) - 180];
}

async function sampleRelief(houses) {
  const schema = JSON.parse(await fs.readFile(path.join(folder, "🧬️schema", "🔣️relief.schema.json"), "utf8"));
  const validate = new Ajv2020().compile(schema);
  const relief = {};
  for (const [id, site] of Object.entries(houses)) {
    const { latitude, longitude, viewAzimuth } = site;
    const bearings = Array.from({ length: sectors }, (_, i) => (viewAzimuth + i * 360 / sectors) % 360);
    const locations = [[latitude, longitude], ...bearings.flatMap(bearing => distancesM.map(distanceM => pointAt(latitude, longitude, bearing, distanceM)))];
    const query = new URL("https://api.opentopodata.org/v1/eudem25m");
    query.searchParams.set("locations", locations.map(point => point.map(value => value.toFixed(7)).join(",")).join("|"));
    const response = await fetch(query, { signal: AbortSignal.timeout(15000) });
    assert.ok(response.ok, `${id}: HTTP ${response.status}`);
    const data = await response.json();
    assert.equal(data.status, "OK", id);
    assert.equal(data.results.length, locations.length, id);
    const values = data.results.map((sample, index) => {
      assert.equal(sample.dataset, "eudem25m", id);
      assert.ok(Math.abs(sample.location.lat - locations[index][0]) < 0.000001, id);
      assert.ok(Math.abs(sample.location.lng - locations[index][1]) < 0.000001, id);
      return sample.elevation === null ? null : Math.round(sample.elevation * 10) / 10;
    });
    const [originM, ...heights] = values;
    assert.ok(Number.isFinite(originM), `${id}: the concept origin has no elevation sample`);
    const elevationM = bearings.map((_, i) => heights.slice(i * distancesM.length, (i + 1) * distancesM.length));
    relief[id] = { at: [longitude, latitude], originM, bearings, distancesM, elevationM };
    console.log(`${id}: ${originM} m, ${heights.filter(value => value !== null).length}/${heights.length} points`);
    await delay(1100);
  }
  assert.ok(validate(relief), JSON.stringify(validate.errors));
  return relief;
}

module.exports = { pointAt, sampleRelief };

if (require.main === module) (async () => {
  const houses = JSON.parse(await fs.readFile(sitesPath, "utf8"));
  const relief = await sampleRelief(houses);
  await fs.writeFile(path.join(folder, "🔣️relief.json"), JSON.stringify(relief, null, 2) + "\n");
})().catch(error => {
  console.error(error.message);
  process.exitCode = 1;
});
