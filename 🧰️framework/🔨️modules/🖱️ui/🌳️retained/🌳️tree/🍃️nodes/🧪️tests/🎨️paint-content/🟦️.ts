/** 🧪️ The React lane reader reassembles the same paged text from the same pages, and lodash cuts them. */
import { expect, test } from "bun:test";
import _ from "lodash";
import { parseWindowResourcePage, windowResourceOwner, windowResourceTextDigest, WINDOW_RESOURCE } from "@semio-tech/ui-contract/window-resource";
import { SceneLaneResourceReader } from "../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/📥️resources/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("a paged document lane is whole after its last page", () => {
  const text = JSON.stringify({ layers: [], pad: fixture.lane.filler.repeat(fixture.lane.fillerBytes) });
  const pages = _.chunk([...text], WINDOW_RESOURCE.pageBytes).map((characters) => characters.join(""));
  expect(pages.length).toBe(fixture.lane.pages);
  const bodyKey = "framework.scene.paint2d.documentSync";
  const hash = windowResourceTextDigest([text]);
  const key = `${WINDOW_RESOURCE.prefix}${windowResourceOwner(fixture.window, `${fixture.surface}/${bodyKey}/0`)}.${hash}.${Buffer.byteLength(text)}`;
  const page = (index: number) => parseWindowResourcePage(`${key}.${index}`)!;
  const reader = new SceneLaneResourceReader({ bodyKey, ref: { lane: "documentSync", bytes: text.length, hash }, segments: [{ carrier: {} as never, page: page(1) }] });
  for (const [at, part] of pages.entries()) {
    expect(reader.text).toBeUndefined();
    expect(reader.request?.index).toBe(at + 1);
    expect(reader.accept(page(at + 1), part)).toBe(true);
  }
  expect(reader.text).toBe(text);
});
