/** 🧭️ Who is offered to open a picked file, against the neutral cases. */
import { expect, it } from "vitest";
import Ajv from "ajv";
import { OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID, type AppDefinition } from "@semio-tech/framework";
import { openExtensionRouteV1, openFileExtensionsV1, openWithCandidatesV1 } from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.ts";
import { naturalFileConvertsV1, naturalFileFormatV1, naturalFileSaveNameV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import fixture from "./🔣️.json";

const definition = (id: keyof typeof fixture.apps): AppDefinition => {
  const row = fixture.apps[id];
  const args = Object.entries({ formatKind: row.formatKind, extension: row.extension, mediaType: "application/octet-stream", binary: false, ...("openExtensions" in row ? { openExtensions: row.openExtensions } : {}) }).map(([argument, value]) => ({ id: argument, default: value }));
  return { id, role: row.role, dialect: { artifactKind: row.artifactKind, standard: "1", subset: "*" }, windowKinds: [], commands: [{ id: OPEN_ARTIFACT_FILE_ACTION_ID, args }, { id: SAVE_ARTIFACT_FILE_ACTION_ID, args }], io: { importFormats: [row.formatKind], exportFormats: [row.formatKind] } } as unknown as AppDefinition;
};
const owner = (id: keyof typeof fixture.apps) => ({ handle: { pluginId: id }, app: definition(id) });

it("offers each editor's natural and additional extensions even when absent from the catalogue", () => {
  const extensions = openFileExtensionsV1([".xml"], [definition("energy")]);
  expect(extensions).toEqual([".xml", ".idf", ".epjson", ".gbxml"]);
});

it("validates the neutral cases using Ajv", () => { expect(new Ajv({ allowUnionTypes: true }).validate(fixture.schema, fixture.cases)).toBe(true); });
it.each(fixture.cases)("$name", ({ extensions, installed, routed, host, offered }) => {
  const programs = (installed as (keyof typeof fixture.apps)[]).map((id) => ({ handle: { pluginId: id }, manifest: { apps: [definition(id)] } }));
  const candidates = openWithCandidatesV1({ programs, extensions, routed: routed === null ? null : owner(routed as keyof typeof fixture.apps), host: host === null ? null : { pluginId: host, appId: host } });
  expect(candidates.map((entry) => entry.app.id)).toEqual(offered);
});
it("never saves a converted file over its original", () => {
  const app = definition("bim"), format = naturalFileFormatV1(app)!;
  expect(naturalFileConvertsV1(app, format)).toBe(true);
  expect(naturalFileConvertsV1(definition("ifc4"), format)).toBe(false);
  expect(naturalFileSaveNameV1("Haus.ifc", app.id, ".ifc", new Date(0), true)).toBe("Haus-semio.ifc");
  expect(naturalFileSaveNameV1("Haus-semio.ifc", app.id, ".ifc", new Date(0), true)).toBe("Haus-semio.ifc");
  expect(naturalFileSaveNameV1("Haus.ifc", app.id, ".ifc", new Date(0))).toBe("Haus.ifc");
});
it.each(fixture.routes)("routes $fileName by a further open extension", ({ fileName, installed, artifactRef }) => {
  const programs = (installed as (keyof typeof fixture.apps)[]).map((id) => ({ handle: { pluginId: id }, manifest: { apps: [definition(id)] } }));
  const route = openExtensionRouteV1({ programs, fileName, host: null });
  expect(route?.kind === "routed" ? route.artifactRef : null).toBe(artifactRef);
});
it("passes over a window with a file action of its own, such as a weather import", () => {
  const app = definition("energy"), shadowed = { ...app, windowKinds: [{ id: "simulation", actions: [{ id: OPEN_ARTIFACT_FILE_ACTION_ID, args: [] }] }] } as unknown as AppDefinition;
  expect(naturalFileFormatV1(shadowed)).toEqual(naturalFileFormatV1(app));
  expect(naturalFileFormatV1(app)).not.toBeNull();
});
