/** 🧪️ Third-party readers (fflate, d3-geo, TextDecoder) check the Python-written format vectors. */
import { geoMercator } from "d3-geo";
import { unzipSync } from "fflate";
import { describe, expect, it } from "vitest";
import vectors from "../🧫️fixtures/🗂️formats/🔣️.json";

const decode = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));
const view = (bytes: Uint8Array) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

describe("gismap exchange format vectors", () => {
  it("are archives a third-party inflater opens with the listed entries", () => {
    for (const archive of vectors.archives) expect(Object.keys(unzipSync(decode(archive.bytes)))).toEqual(archive.entries);
    const bomb = vectors.archives.find((archive) => archive.refused)!;
    expect(unzipSync(decode(bomb.bytes))["a.shp"]!.length).toBeGreaterThan(32 * 1024 * 1024);
  });

  it("are shapefiles whose header, length and record count agree with their attribute tables", () => {
    for (const vector of vectors.shapefile) {
      const shp = decode(vector.shp);
      expect([view(shp).getInt32(0), view(shp).getInt32(24) * 2, view(shp).getInt32(28, true)]).toEqual([9994, shp.length, 1000]);
      let records = 0;
      for (let at = 100; at < shp.length; at += 8 + view(shp).getInt32(at + 4) * 2) records += 1;
      expect([records, view(decode(vector.dbf)).getUint32(4, true)]).toEqual([vector.shapes.length, vector.rows.length]);
    }
    expect(new TextDecoder("windows-1252").decode(decode(vectors.shapefile[0]!.dbf))).toContain("Zürich €");
  });

  it("place Web Mercator metres where d3-geo places them", () => {
    const mercator = geoMercator().scale(6_378_137).translate([0, 0]);
    for (const point of vectors.crs.points.filter((entry) => entry.system === "webMercator")) {
      const [x, y] = point.projected as [number, number];
      const degrees = mercator.invert!([x, -y])!;
      for (const [index, expected] of point.degrees.entries()) expect(Math.abs(degrees[index]! - expected)).toBeLessThan(point.tolerance);
    }
  });
});
