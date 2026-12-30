import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { parse as parseGraphql } from "graphql";
import protobuf from "protobufjs";
import artifactSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json" with { type: "json" };
import diffSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json" with { type: "json" };
import mutationSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json" with { type: "json" };
import placementSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📍change-representation-placement/🧬️schema/🔣️.json" with { type: "json" };
import mutation from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍change-representation-placement/✏️moves/🦠️mutation/🔣️.json" with { type: "json" };
import expected from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍change-representation-placement/✏️moves/🔺️diff/🔣️.json" with { type: "json" };
import before from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍change-representation-placement/✏️moves/📸️snapshot/⬅️before/🔣️.json" with { type: "json" };
import { parseCurationDiff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { parseCurationSnapshot } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import { diff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📍change-representation-placement/🔺️diff/🟦️.ts";

test("placement diff assigns and resets without carrying mesh data", () => {
  const base = parseCurationSnapshot(before);
  const placed = structuredClone(base);
  const current = placed.stockExtra.find(row => row.id === mutation.objectId)!.representations.find(row => row.id === mutation.representationId)!;
  current.placement = mutation.placement;
  const set = diff(mutation, base);
  const reset = diff({ objectId: mutation.objectId, representationId: mutation.representationId }, placed);
  const patch = (value: any) => value.stockExtra.modified[0].patch.representations.modified[0].patch;
  expect(patch(set)).toEqual({ placement: { placement: mutation.placement } });
  expect(patch(set)).toEqual(expected.stockExtra.modified[0].patch.representations.modified[0].patch);
  const guarded = structuredClone(base);
  const mesh = guarded.stockExtra.find(row => row.id === mutation.objectId)!.representations.find(row => row.id === mutation.representationId)!;
  Object.defineProperty(mesh.source, "positions", { get() { throw new Error("mesh must not be scanned"); } });
  expect(patch(diff(mutation, guarded))).toEqual(patch(set));
  expect(diff({ ...mutation, placement: { ...mutation.placement, scale: 0 } }, base)).toEqual({});
  expect(patch(reset)).toEqual({ placement: {} });
  const ajv = new Ajv({ strict: false });
  ajv.addSchema({ $id: artifactSchema.$id, $defs: artifactSchema.$defs });
  expect(mutationSchema.oneOf.some(item => item.$ref === placementSchema.$id)).toBe(true);
  const validate = ajv.compile({ $defs: diffSchema.$defs, $ref: "#/$defs/CurationRepresentationPatch" });
  for (const value of [set, reset]) { expect(parseCurationDiff(value)).toEqual(value); expect(validate(patch(value))).toBe(true); }
  expect(validate({ placement: { foreign: true } })).toBe(false);
  expect(() => parseCurationDiff({ stockExtra: { modified: [{ id: mutation.objectId, patch: { representations: { modified: [{ id: mutation.representationId, patch: { placement: { foreign: true } } }] } } }] } })).toThrow();
});

test("placement aggregate and slot are present in GraphQL and protobuf", () => {
  const read = (path: string) => readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/" + path, import.meta.url), "utf8");
  const doc = parseGraphql(read("🧬️schema/🔺️diff/🔗️.graphql"));
  const fields = (name: string) => (doc.definitions.find((item: any) => item.name?.value === name) as any)?.fields?.map((field: any) => [field.name.value, field.type.name?.value]);
  expect(fields("CurationRepresentationPatch")).toContainEqual(["placement", "CurationPlacementSlot"]);
  expect(fields("CurationPlacementSlot")).toContainEqual(["placement", "Placement"]);
  const aggregate: any = parseGraphql(read("🧬️schema/🧬️mutations/🔗️.graphql")).definitions.find((item: any) => item.name?.value === "SourcingMutationInput");
  expect(aggregate.fields.some((f: any) => f.name.value === "changeRepresentationPlacement" && f.type.name?.value === "ChangeRepresentationPlacementInput")).toBe(true);
  const root = new protobuf.Root();
  protobuf.parse(read("🧬️schema/🛰️.proto"), root, { keepCase: true });
  protobuf.parse(read("🧬️schema/🔺️diff/🛰️.proto"), root, { keepCase: true });
  const type = root.lookupType("semio.s.sourcing.curation.diff.CurationRepresentationPatch");
  expect(type.fields.placement.id).toBe(2);
  for (const value of [{}, { placement: {} }, { placement: { placement: mutation.placement } }]) expect(type.toObject(type.decode(type.encode(type.fromObject(value)).finish()), { arrays: true })).toEqual(value);
  const input = protobuf.parse(read("🧬️schema/🧬️mutations/🛰️.proto"), { keepCase: true }).root.lookupType("semio.s.sourcing.curation.mutation.SourcingMutation");
  expect(input.fields.change_representation_placement.id).toBe(15);
});
