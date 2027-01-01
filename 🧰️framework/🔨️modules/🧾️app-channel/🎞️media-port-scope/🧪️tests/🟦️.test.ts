import { expect, test } from "bun:test";
import { decodeAppCommand, encodeAppCommand } from "../../🎛️command-codec/🟦️.ts";
import { APP_CHANNEL_VERSION } from "../../🔢️request-sequence/🟦️.ts";
import { parseMediaExportPort, qualifyMediaExportPort } from "../🟦️.ts";
import wire from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json";
import scope from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎚️media-port-scope/🔣️.json";

test("media submission keeps the exact Rust wire frame for the admitted channel", () => {
  const { fields, bytes, hex } = wire.commands.submit;
  const command = {
    SubmitMediaExport: {
      seq: BigInt(fields.seq),
      port: fields.port,
      expected_parent_document_id: fields.expectedParentDocumentId,
      expected_base_revision: BigInt(fields.expectedBaseRevision),
      checkpoint_id: fields.checkpointId as string | null,
      variant: fields.variant,
    },
  };
  expect(APP_CHANNEL_VERSION).toBe(wire.channelVersion);
  expect(decodeAppCommand(new Uint8Array(bytes))).toEqual(command);
  expect(Buffer.from(encodeAppCommand(command)).toString("hex")).toBe(hex);
});

test("qualified media ports agree with the shared native corpus", () => {
  for (const { input, valid, base, window, generation } of scope.cases) {
    if (!valid) {
      expect(() => parseMediaExportPort(input)).toThrow();
      continue;
    }
    const token = generation === null ? null : BigInt(generation);
    expect(parseMediaExportPort(input)).toEqual({ port: base, windowId: window, generation: token });
    if (base !== null && window !== null && token !== null) expect(qualifyMediaExportPort(base, window, token)).toBe(input);
  }
});
