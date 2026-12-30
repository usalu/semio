/** 🧪️ The kept board view fixture against its JSON schema (ajv) and a reference of the rule written without the Rust. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import type { BlockBoardView } from "../🧬️schema/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

type Camera = { x: number; y: number; zoom: number };
const shown = (kept: BlockBoardView) => {
  const applies = kept.zoom > 0 && kept.revision === fixture.framingRevision;
  return { camera: applies ? { x: kept.x, y: kept.y, zoom: kept.zoom } : fixture.authored, framing: !applies || kept.fitted };
};
const published = (window: string, args: { camera: Camera; fitted?: boolean }): BlockBoardView | null =>
  window === "board" && args.camera.zoom > 0 ? { ...args.camera, revision: fixture.framingRevision, fitted: args.fitted === true } : null;

describe("block board kept view", () => {
  const valid = new Ajv({ strict: false }).compile(schema);

  test("every kept view in the fixture satisfies the schema", () => {
    for (const row of fixture.shown) expect(valid({ view: row.kept })).toBe(true);
    for (const row of fixture.published) if (row.kept) expect(valid({ view: row.kept })).toBe(true);
    expect(valid({ view: { x: 0, y: 0, zoom: -1, revision: 0, fitted: false } })).toBe(false);
  });

  test("shows the fixture's camera and framing", () => {
    for (const row of fixture.shown) expect(shown(row.kept), row.name).toEqual({ camera: row.camera, framing: row.framing });
  });

  test("keeps what the fixture publishes", () => {
    for (const row of fixture.published) expect(published(row.window, row.args), row.name).toEqual(row.kept);
  });
});
