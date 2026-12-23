/** 🧪️ The shared media route against its fixture, with `sharp` as the independent reader of image content. */
import sharp from "sharp";
import { describe, expect, it } from "vitest";
import { groupMediaRoutesV1, mediaContentTypeV1, mediaPasteTakesTextV1, mediaPortsV1, pasteClientPointV1, routeMediaFileV1 } from "../🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json";

const bytes = (hex: string): Uint8Array => new Uint8Array(Buffer.from(hex, "hex"));

describe("🧭️ media route", () => {
  it("reads the ports in declaration order and skips incomplete declarations", () => {
    expect(mediaPortsV1(rows.commands)).toEqual(rows.ports);
  });

  it("routes every file of the shared cases", () => {
    for (const row of rows.files) {
      const route = routeMediaFileV1(rows.ports, { declaredType: row.declaredType, size: row.size, head: bytes(row.headHex) });
      expect({ kind: route.kind, mimeType: route.mimeType, ...("port" in route ? { port: rows.ports.indexOf(route.port) } : {}) }, row.name).toEqual(row.expected);
    }
  });

  it("sorts several files by the action that takes them", () => {
    for (const row of rows.drops) {
      const routes = row.files.map(([, head, size]) => routeMediaFileV1(rows.ports, { declaredType: "", size: size as number, head: bytes(head as string) }));
      const sorted = groupMediaRoutesV1(routes);
      expect({ groups: sorted.groups.map((group) => ({ port: rows.ports.indexOf(group.port), files: group.files })), refused: sorted.refused, unrouted: sorted.unrouted }, row.name).toEqual({ groups: row.groups, refused: row.refused, unrouted: row.unrouted });
    }
  });

  it("decides the paste lane and the paste point by the shared cases", () => {
    for (const row of rows.paste) expect(mediaPasteTakesTextV1(row.ports ? rows.ports : [], row.retained ? rows.retainedLane : undefined, row.text ?? undefined, row.files, row.retained), row.name).toBe(row.takesText);
    const [x, y, width, height] = rows.view as [number, number, number, number];
    for (const row of rows.points) expect(pasteClientPointV1(row.pointer ? { x: row.pointer[0]!, y: row.pointer[1]! } : undefined, { x, y, width, height }), row.name).toEqual({ x: row.expected[0], y: row.expected[1] });
  });

  it("names the format sharp reads from the same bytes", async () => {
    const source = () => sharp({ create: { width: 2, height: 2, channels: 4, background: "#f00" } });
    const files = [await source().png().toBuffer(), await source().jpeg().toBuffer(), await source().gif().toBuffer(), await source().webp().toBuffer(), Buffer.from('<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="2" height="2"/>')];
    for (const file of files) {
      const { format } = await sharp(file).metadata();
      expect(mediaContentTypeV1(new Uint8Array(file))).toBe(format === "svg" ? "image/svg+xml" : `image/${format}`);
    }
  });
});
