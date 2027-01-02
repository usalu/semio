/** 🪪️ Checks the World revision reader against the neutral schema and Ajv. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/🪪️committed-revision/🔣️.json";
import catalog from "../../../🧬️contract/🧵️retained/🎬️scene/🧾️typed/📇️catalog.json";
import { world3dCommittedRevisionV1 } from "../../🌐️world3d/🟦️.ts";
import { world3dSceneFromLanes } from "../../🛤️lanes/🟦️.ts";

test("the revision is exact, lowercase and survives scene lane assembly", () => {
  const valid = new Ajv().compile(fixture.schema);
  expect(catalog.records.World3dScene.fields).toContainEqual(["committedRevision", "?text"]);
  for (const row of fixture.cases) {
    expect(valid(row.value)).toBe(row.valid);
    const scene = world3dSceneFromLanes({ cameraJson: "{}", meshesJson: "[]", instancesJson: "[]", selectionJson: "{}", committedRevision: row.value as string }, new Map());
    expect(world3dCommittedRevisionV1(scene)).toBe(row.valid ? row.value : undefined);
  }
  expect(world3dCommittedRevisionV1({ cameraJson: "{}", meshesJson: "[]", instancesJson: "[]", selectionJson: "{}" })).toBeUndefined();
});


test("the retained typed scene projects the full revision as an owned source field", async () => {
  const { OwnedUiSceneProjectionCursor } = await import("@semio-tech/ui-contract/retained/scene/typed");
  const { OwnedUiSceneCursor } = await import("@semio-tech/ui-contract/retained/scene");
  const { RetainedUiTypedCursor } = await import("@semio-tech/ui-contract/retained/wire/typed");
  const { encodePackValue } = await import("@semio-tech/framework/packs");
  const text = (value: string) => { const bytes = Buffer.from(value); return Buffer.concat([Buffer.from([6, bytes.length]), bytes]); };
  const revision = String(fixture.cases[0]!.value);
  const fields: [string, Buffer][] = [["cameraJson", text("{}")], ["meshesJson", text("[]")], ["instancesJson", text("[]")], ["selectionJson", text("{}")], ["committedRevision", Buffer.concat([Buffer.from([9]), text(revision)])]];
  const bytes = Buffer.concat([Buffer.from([13, fields.length]), ...fields.flatMap(([key, value]) => [text(key), value])]);
  const grant = { maxItems: 1, maxBytes: 4096 };
  const finish = (cursor: { advance: (grant: typeof grant) => { kind: string }; failure?: string | null }) => { for (let i = 0; i < 200000; i++) { const next = cursor.advance(grant); if (next.kind === "ready") return; if (next.kind === "rejected") throw new Error(cursor.failure ?? "rejected"); } throw new Error("cursor did not finish"); };
  const retire = (cursor: { advance: (grant: typeof grant) => { kind: string } }) => { for (let i = 0; i < 200000; i++) if (cursor.advance(grant).kind === "complete") return; throw new Error("retirement did not finish"); };
  const close = (cursor: { beginClose: () => void; closeStep: (grant: typeof grant) => { kind: string } }) => { cursor.beginClose(); for (let i = 0; i < 200000; i++) if (cursor.closeStep(grant).kind === "complete") return; throw new Error("close did not finish"); };
  const wire = new RetainedUiTypedCursor(encodePackValue({ type: "surface", kind: "world-3d", docSchema: "world-3d@1", doc: { bytes: Array.from(bytes) }, bindings: [] }), "component");
  finish(wire); const input = wire.takeResult()!; close(wire);
  const parser = new OwnedUiSceneCursor(input); retire(input.beginClose()); finish(parser); const scene = parser.takeResult()!; close(parser);
  const projection = new OwnedUiSceneProjectionCursor(scene, { usizeBits: 64 }); retire(scene.beginClose()); finish(projection); const prepared = projection.takeResult()!; close(projection);
  const reader = prepared.beginRecord(); let source: number | null | undefined;
  for (;;) { const current = reader.advance(grant); if (current.kind === "value") source = current.value.fields.find(field => field.name === "committedRevision")?.source; if (current.kind === "complete") break; }
  expect(source).toBeNumber();
  const option = prepared.beginValue(source!); let textId: number | undefined;
  for (;;) { const current = option.advance(grant); if (current.kind === "value" && current.value.kind === "some") textId = current.value.first; if (current.kind === "complete") break; }
  expect(textId).toBeNumber();
  const textReader = prepared.beginText(textId!); let actual = "";
  for (;;) { const current = textReader.advance(grant); if (current.kind === "text") actual += current.value; if (current.kind === "complete") break; }
  expect(actual).toBe(revision);
  retire(textReader.beginClose()); retire(option.beginClose()); retire(reader.beginClose()); retire(prepared.beginClose());
});
