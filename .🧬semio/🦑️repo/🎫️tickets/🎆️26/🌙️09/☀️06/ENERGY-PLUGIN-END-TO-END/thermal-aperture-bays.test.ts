import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Box3, Vector3 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/aperture-bays.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/aperture-bays.json";

test("interleaved apertures use each host's bays including explicitly authored openings", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const [index, window] of fixture.windows.entries()) {
    const siblings = fixture.windows.filter((sibling) => sibling.host === window.host);
    const previous = fixture.windows.slice(0, index).filter((sibling) => sibling.host === window.host);
    const host = new Box3(new Vector3(0, 0, 0), new Vector3(fixture.hostWidth, 0, 4));
    const center = window.authoredCenter ?? host.getSize(new Vector3()).x * (previous.length + 0.5) / siblings.length;
    const opening = new Box3(new Vector3(center - fixture.apertureWidth / 2, 0, 1), new Vector3(center + fixture.apertureWidth / 2, 0, 2));
    expect(opening.getCenter(new Vector3()).x).toBe(window.center);
    expect(opening.getSize(new Vector3()).x).toBe(fixture.apertureWidth);
    expect(host.containsBox(opening)).toBe(true);
  }
});
