/** 🔮️ Independent Layout Clipboard placement and schema oracle. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import { vec2 } from "gl-matrix";
import fixture from "./🔣️.json";
import pagedIndexFixture from "../📇️index/🧪️tests/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import pasteSchema from "../🧬️schema/🧪️paste-metadata.json";
import snapshotSchema from "../../../🧬️schema/📸️snapshot/🔣️.json";
import questionSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧾️dictionary/🧬️schema/🔣️.json";
import artifactSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json";
import blobSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/📦️blob/🧬️schema/🔣️.json";
import linkSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/🔣️.json";
import childSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🪆️child/🧬️schema/🔣️.json";

test("the Clipboard schema bounds its self-contained selection", () => {
  const ajv = new Ajv();
  for (const keyword of ["x-semio-state", "x-semio-child-kind", "x-semio-child-standard", "x-semio-child-subset", "x-semio-link-roles", "x-semio-ui"]) ajv.addKeyword(keyword);
  const valid = ajv.addSchema(questionSchema).addSchema(artifactSchema).addSchema(blobSchema).addSchema(linkSchema).addSchema(childSchema).addSchema(snapshotSchema).compile(schema);
  const rect = fixture.typedPacket.frames[0];
  expect(valid(fixture.typedPacket)).toBe(true);
  const image = { kind: "image", id: "frame-image-1", layerId: "layer-1", bounds: rect.bounds, locked: null, visible: null, linkId: "link-missing" };
  const link = { id: "link-missing", path: fixture.expectedLink, hash: "sha256:missing", width: 100, height: 100, dpi: 300, colorProfile: null, state: "missing", proxyDataUrl: null };
  expect(valid({ schema: fixture.schema, frames: [image], stories: [], links: [link], paragraphStyles: [], characterStyles: [], groups: [] })).toBe(true);
  expect(valid({ schema: fixture.schema, frames: [image], stories: [], links: [{ id: link.id }], paragraphStyles: [], characterStyles: [], groups: [] })).toBe(false);
  expect(valid({ schema: fixture.schema, frames: [{}], stories: [], links: [], paragraphStyles: [], characterStyles: [], groups: [] })).toBe(false);
  expect(valid({ schema: fixture.schema, frames: [], stories: [], links: [], paragraphStyles: [], characterStyles: [], groups: [] })).toBe(false);
});

for (const row of fixture.geometry) test(row.anchor, () => {
  const origin = vec2.fromValues(...row.origin as [number, number]);
  const offset = row.anchor === "middle" ? vec2.fromValues(row.size[0] / 2, row.size[1] / 2) : vec2.create();
  const result = row.position ? vec2.sub(vec2.create(), row.position as [number, number], offset) : origin;
  expect(Array.from(result)).toEqual(row.expected);
});

test("Cut writes exactly the editable selection", () => {
  expect(fixture.cutSelection.filter((row) => !row.locked).map((row) => row.id)).toEqual(fixture.expectedCutIds);
});

test("selection ordering uses the original identities", () => {
  const indices = fixture.cutSelection.map((_, index) => index).sort((a, b) => fixture.cutSelection[a].id < fixture.cutSelection[b].id ? -1 : fixture.cutSelection[a].id > fixture.cutSelection[b].id ? 1 : 0);
  expect(indices).toEqual(fixture.expectedSelectionOrder);
});

test("style references are unique", () => {
  expect([...new Set(fixture.paragraphRefs)]).toEqual(fixture.expectedParagraphRefs);
});

test("Paste metadata validation agrees with the neutral cases", () => {
  const shape = new Ajv().compile(pasteSchema);
  for (const { schema, class: mediaClass, text, expected } of fixture.pasteInputs) {
    const value = { schema, class: mediaClass, text };
    const result = !shape(value) ? "unreadable" : new TextEncoder().encode(text).length > 4 ? "overLimit" : mediaClass !== "twoD" ? "incompatible" : "accepted";
    expect(result).toBe(expected);
  }
});

test("paged Clipboard index follows the shared swap sequence", () => {
  const values = [...pagedIndexFixture.input];
  for (const [left, right] of pagedIndexFixture.swaps) {
    const pair = vec2.fromValues(values[left], values[right]);
    vec2.set(pair, pair[1], pair[0]);
    values[left] = pair[0]; values[right] = pair[1];
  }
  expect(values).toEqual(pagedIndexFixture.expected);
});
