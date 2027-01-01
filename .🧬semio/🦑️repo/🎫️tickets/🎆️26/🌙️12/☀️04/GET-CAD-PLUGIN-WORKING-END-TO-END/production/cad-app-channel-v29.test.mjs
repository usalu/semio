import { expect, test } from "bun:test";
import fixture from "./cad-app-channel-v29.instances.json" with { type: "json" };

const root = new URL("../../../../../../../../", import.meta.url);
const load = name => import(new URL(`🧰️framework/🔨️modules/${name}`, root));
const { encodeAppCommand, decodeAppCommand } = await load("🧾️app-channel/🎛️command-codec/🟦️.ts");
const { APP_CHANNEL_VERSION, admitGuestChannelVersion } = await load("🧾️app-channel/🔢️request-sequence/🟦️.ts");
const { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } = await load("🌐️browser-bundle/🎯️action-handoff/🟦️.ts");
const { MediaCommands } = await load("🧾️app-channel/🎬️media-commands/🟦️.ts");
const { qualifyMediaExportPort } = await load("🧾️app-channel/🎞️media-port-scope/🟦️.ts");
const { default: native } = await import(new URL(
  "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json", root), { with: { type: "json" } });
const commands = fixture.examples.map(({ port, checkpoint }) => ({ SubmitMediaExport: {
  seq: BigInt(fixture.seq), port, expected_parent_document_id: fixture.parentDocument,
  expected_base_revision: BigInt(fixture.revision), checkpoint_id: checkpoint, variant: fixture.variant,
} }));

test("native v29 admission and signed browser request admission share the same version", () => {
  expect(APP_CHANNEL_VERSION).toBe(fixture.channelVersion);
  expect(BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION).toBe(fixture.channelVersion);
  expect(admitGuestChannelVersion(fixture.channelVersion, APP_CHANNEL_VERSION)).toBeNull();
  expect(admitGuestChannelVersion(fixture.channelVersion + 1, APP_CHANNEL_VERSION)?.code).toBe("plugin.channel-mismatch");
});

for (const [index, { hex }] of fixture.examples.entries()) {
  test(`ordinary or qualified v29 submit ${index + 1} matches the neutral bytes`, () => {
    const bytes = Buffer.from(hex, "hex");
    expect(bytes[0]).toBe(fixture.tag);
    expect(Buffer.from(encodeAppCommand(commands[index]))).toEqual(bytes);
    expect(decodeAppCommand(bytes)).toEqual(commands[index]);
    expect(() => decodeAppCommand(Buffer.concat([bytes, Buffer.from([0, 0])]))).toThrow();
  });
}

test("the media command sends the prequalified port without building another scope", async () => {
  const command = commands[1].SubmitMediaExport;
  expect(qualifyMediaExportPort(fixture.examples[0].port, fixture.windowId, BigInt(fixture.windowGeneration))).toBe(command.port);
  const sent = [];
  const media = new MediaCommands({ nextSeq: () => Number(fixture.seq), send: async body => { sent.push(body); return []; } });
  await media.submitMediaExport(command.port, command.expected_parent_document_id, command.expected_base_revision, command.checkpoint_id, command.variant);
  expect(sent).toEqual([commands[1]]);
});

test("native Rust vectors retain Unicode and revisions beyond the JavaScript safe integer range", () => {
  expect(native.channelVersion).toBe(fixture.channelVersion);
  for (const { fields, bytes, hex } of [native.commands.submit, native.commands.submitCheckpoint]) {
    const expected = { SubmitMediaExport: { seq: BigInt(fields.seq), port: fields.port,
      expected_parent_document_id: fields.expectedParentDocumentId, expected_base_revision: BigInt(fields.expectedBaseRevision),
      checkpoint_id: fields.checkpointId, variant: fields.variant } };
    expect(decodeAppCommand(Uint8Array.from(bytes))).toEqual(expected);
    expect(Buffer.from(encodeAppCommand(expected)).toString("hex")).toBe(hex);
  }
});
