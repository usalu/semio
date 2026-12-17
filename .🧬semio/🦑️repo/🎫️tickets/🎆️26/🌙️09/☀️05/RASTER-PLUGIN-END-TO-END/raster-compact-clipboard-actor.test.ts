
import {describe, expect, it} from "vitest";
import {createBrowserActorAppCommandRequestV1} from "@semio-tech/framework/browser-bundle/action-handoff/command";
import {decodeAppCommand} from "@semio-tech/framework/app-channel";
import {decodePackValue} from "@semio-tech/framework/packs";

const owner = {
  scope: {spaceId: "test-space", documentId: "test-raster"},
  verifiedSurfaceId: "raster-composite", appChannelVersion: 25 as const,
  activationGeneration: "1", instanceId: 7, surfaceRevision: 1, actionSequence: 11,
};
const address = {owner: {app: {pluginId: "s.raster", appId: "s.raster.raster@1/*#editor"}}, commandId: "paste"};
const request = (schema: string, packBytes: number[]) =>
  createBrowserActorAppCommandRequestV1(owner, {address, arguments: {fragment: {schema, packBytes}}}, {locale: "en", terminology: "native"});

function argumentsFromRequest(value: ReturnType<typeof request>) {
  if (value.payload.kind !== "app-command") throw Error("Expected the app-command route");
  const frame = decodeAppCommand(Uint8Array.from(value.payload.bytes));
  if (!("Command" in frame)) throw Error("Expected a complete AppCommand frame");
  const decoded = decodePackValue(Uint8Array.from(frame.Command.command));
  return (decoded as {arguments: unknown}).arguments;
}

describe("Raster PNG clipboard on the direct browser actor lane", () => {
  it.each(["s.raster.clipboard.v1", "semio.clipboard.png.v1"])("carries an exact 14,739-byte scalar for %s", schema => {
    const png = Uint8Array.from({length: 14_739}, (_, index) => (index * 47 + 137) % 256);
    expect(argumentsFromRequest(request(schema, Array.from(png)))).toEqual({fragment: {schema, packBytes: png}});
  });

  it("preserves other fragment carriers and the admitted actor body limit", () => {
    const schema = "stdio.pdf.clipboard.objects";
    expect(argumentsFromRequest(request(schema, [0, 65, 255]))).toEqual({fragment: {schema, packBytes: [0, 65, 255]}});
    const type = "semio.clipboard.png.v1";
    const admitted = request(type, new Array(250_000).fill(255));
    expect(admitted.payload.kind).toBe("app-command");
    expect(() => request(type, new Array(262_144).fill(255))).toThrow(/invalid bounded bytes/);
  });
});
