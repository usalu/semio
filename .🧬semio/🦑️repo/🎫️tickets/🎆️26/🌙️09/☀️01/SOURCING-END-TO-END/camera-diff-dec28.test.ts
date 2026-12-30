import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { parse as parseGraphql } from "graphql";
import protobuf from "protobufjs";
import artifactSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json" with { type: "json" };
import mutationSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json" with { type: "json" };
import cameraMutationSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📷change-image-camera/🧬️schema/🔣️.json" with { type: "json" };
import diffSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json" with { type: "json" };
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/camera-slot.json" with { type: "json" };
import before from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📷change-image-camera/🚫️removes-camera/📸️snapshot/⬅️before/🔣️.json" with { type: "json" };
import { parseCurationDiff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { parseCurationSnapshot } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import { diff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📷change-image-camera/🔺️diff/🟦️.ts";

test("camera diff adds and removes the sparse camera slot", () => {
  const base = parseCurationSnapshot(before);
  const image = base.stockExtra.find(row => row.id === fixture.objectId)!.images.find(row => row.id === fixture.imageId)!;
  expect(image.camera).toBeDefined();
  const remove = diff({ objectId: fixture.objectId, imageId: fixture.imageId }, base);
  const without = structuredClone(base);
  delete without.stockExtra.find(row => row.id === fixture.objectId)!.images.find(row => row.id === fixture.imageId)!.camera;
  const add = diff({ objectId: fixture.objectId, imageId: fixture.imageId, camera: fixture.camera }, without);
  const slot = (value: any) => value.stockExtra.modified[0].patch.images.modified[0].patch.camera;
  expect(slot(remove)).toEqual({});
  expect(slot(add)).toEqual({ camera: fixture.camera });
  expect(mutationSchema.oneOf.some(item => item.$ref === cameraMutationSchema.$id)).toBe(true);
  const ajv = new Ajv({ strict: false });
  ajv.addSchema({ $id: artifactSchema.$id, $defs: artifactSchema.$defs });
  const validateMutation = ajv.compile(cameraMutationSchema);
  expect(validateMutation({ mutation: "changeImageCamera", objectId: fixture.objectId, imageId: fixture.imageId, camera: fixture.camera })).toBe(true);
  expect(validateMutation({ mutation: "changeImageCamera", objectId: fixture.objectId, imageId: fixture.imageId })).toBe(true);
  const validate = ajv.compile({ $defs: diffSchema.$defs, $ref: "#/$defs/CurationImagePatch" });
  for (const value of [remove, add]) {
    expect(parseCurationDiff(value)).toEqual(value);
    expect(validate({ camera: slot(value) })).toBe(true);
  }
  for (const bad of [{ camera: { extra: true } }, { camera: { camera: { ...fixture.camera, rotation: [1] } } }]) {
    expect(validate(bad)).toBe(false);
    expect(() => parseCurationDiff({ stockExtra: { modified: [{ id: fixture.objectId, patch: { images: { modified: [{ id: fixture.imageId, patch: bad }] } } }] } })).toThrow();
  }
});

test("authored GraphQL and protobuf facets retain the camera slot and mutation", () => {
  const read = (path: string) => readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/" + path, import.meta.url), "utf8");
  const document = parseGraphql(read("🧬️schema/🔺️diff/🔗️.graphql"));
  const fields = (name: string) => {
    const node: any = document.definitions.find((item: any) => item.name?.value === name);
    return node?.fields?.map((field: any) => [field.name.value, field.type.name?.value]);
  };
  expect(fields("CurationImagePatch")).toContainEqual(["camera", "CurationCameraSlot"]);
  expect(fields("CurationCameraSlot")).toContainEqual(["camera", "Camera"]);
  const mutation = parseGraphql(read("🧬️schema/🧬️mutations/🔗️.graphql"));
  const aggregate: any = mutation.definitions.find((item: any) => item.name?.value === "SourcingMutationInput");
  expect(aggregate.fields.some((field: any) => field.name.value === "changeImageCamera" && field.type.name?.value === "ChangeImageCameraInput")).toBe(true);
  const root = new protobuf.Root();
  protobuf.parse(read("🧬️schema/🛰️.proto"), root, { keepCase: true });
  protobuf.parse(read("🧬️schema/🔺️diff/🛰️.proto"), root, { keepCase: true });
  const image = root.lookupType("semio.s.sourcing.curation.diff.CurationImagePatch");
  const slot = root.lookupType("semio.s.sourcing.curation.diff.CurationCameraSlot");
  expect(image.fields.camera.id).toBe(2);
  expect(slot.fields.camera.resolvedType?.name ?? slot.fields.camera.type).toBe("semio.s.sourcing.curation.artifact.Camera");
  for (const value of [{}, { camera: {} }, { camera: { camera: { position: fixture.camera.position, rotation: fixture.camera.rotation, vertical_field_of_view: fixture.camera.verticalFieldOfView } } }]) {
    const decoded = image.decode(image.encode(image.fromObject(value)).finish());
    expect(image.toObject(decoded, { arrays: true })).toEqual(value);
  }
  const aggregateProto = protobuf.parse(read("🧬️schema/🧬️mutations/🛰️.proto"), { keepCase: true }).root.lookupType("semio.s.sourcing.curation.mutation.SourcingMutation");
  expect(aggregateProto.fields.change_image_camera.id).toBe(14);
});
