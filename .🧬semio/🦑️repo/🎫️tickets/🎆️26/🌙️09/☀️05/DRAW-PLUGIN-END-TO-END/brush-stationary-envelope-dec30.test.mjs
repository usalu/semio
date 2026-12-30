import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import sharp from "sharp";

const path = new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧮️geometry/🖌️brush/🔣️.json", import.meta.url);
test("stationary samples form the union of their pressure discs", async () => {
  const cases = JSON.parse(await readFile(path, "utf8"));
  const row = cases.find(value => value.name === "stationary-pen-envelope");
  const radii = row.pressures.map(value => row.size / 2 * (0.15 + 0.85 * value));
  assert(Math.abs(Math.max(...radii) - row.radii[0]) < 1e-12);
  const discs = radii.map(radius => `<circle cx="50" cy="50" r="${radius * 10}"/>`).join("");
  const image = sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">${discs}</svg>`));
  const {data,info} = await image.ensureAlpha().raw().toBuffer({resolveWithObject:true});
  let left = info.width, right = -1;
  for(let y=0;y<info.height;y++) for(let x=0;x<info.width;x++) if(data[(y*info.width+x)*4+3] >= 128){left=Math.min(left,x);right=Math.max(right,x);}
  assert(Math.abs((right-left+1) - row.radii[0]*20) <= 2);
});

test("short pressure fixture preserves the final smoothed radius", async () => {
  const cases = JSON.parse(await readFile(path, "utf8"));
  for(const name of ["short-pen-pressure", "short-pen-pressure-smoothed"]) {
    const row=cases.find(value => value.name === name), radius = pressure => row.size / 2 * (0.15 + 0.85 * pressure);
    const expected=radius(row.pressures[0]) + (radius(row.pressures[1]) - radius(row.pressures[0])) * (1 - 0.8 * row.smoothing);
    assert(Math.abs(expected-row.radii[1]) < 1e-12);
    const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><circle cx="60" cy="60" r="${expected*10}"/></svg>`;
    const {data,info}=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    let left=info.width,right=-1;for(let x=0;x<info.width;x++)if(data[(60*info.width+x)*4+3]>=128){left=Math.min(left,x);right=Math.max(right,x);}
    assert(Math.abs(right-left+1-expected*20)<=2);
  }
});
