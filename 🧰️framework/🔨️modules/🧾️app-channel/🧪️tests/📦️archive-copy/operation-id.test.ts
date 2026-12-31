import { expect, test } from "bun:test";
import Ajv from "ajv";
import protobuf from "protobufjs";
import ids from "./🧫️operation-id.json";
import schema from "./🧫️operation-id.schema.json";
import { encodeAppCommand, decodeAppCommand } from "../../🎛️command-codec/🟦️.ts";
import { encodeAppFrame, decodeAppFrame } from "../../🎞️frame-codec/🟦️.ts";
import { DocumentArchiveLoadHost } from "../../🗃️archive-load-host/🟦️.ts";

test("archive operation u64 remains exact in command, status and host admission", () => {
  expect(new Ajv().validate(schema, ids)).toBe(true);
  for (const id of ids) {
    const operation = BigInt(id);
    const oracle = protobuf.Writer.create().uint64(id).finish();
    for (const kind of ["PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"] as const) {
      const command = kind === "PollDocumentArchiveLoad" ? { PollDocumentArchiveLoad: { seq: 2, operation } } : kind === "CancelDocumentArchiveLoad" ? { CancelDocumentArchiveLoad: { seq: 2, operation } } : { AcknowledgeDocumentArchiveLoad: { seq: 2, operation } };
      const bytes = encodeAppCommand(command);
      expect([...bytes.slice(2)]).toEqual([...oracle]);
      expect(decodeAppCommand(bytes)).toEqual(command);
    }
    const frame = { DocumentArchiveLoad: { in_reply_to: 2, status: { operation, state: "ready" as const, completed: 0, total: 0, ahead: 0, fault: [] } } };
    const bytes = encodeAppFrame(frame);
    expect([...bytes.slice(2, 2 + oracle.length)]).toEqual([...oracle]);
    expect(decodeAppFrame(bytes)).toEqual(frame);
    const host = DocumentArchiveLoadHost.admitted(operation);
    expect(host.step(() => 2)).toEqual({ kind: "send", seq: 2, command: { PollDocumentArchiveLoad: { seq: 2, operation } } });
    expect(host.answer(2, frame).kind).toBe("status");
    expect(host.step(() => 3)).toEqual({ kind: "send", seq: 3, command: { AcknowledgeDocumentArchiveLoad: { seq: 3, operation } } });
  }
});

test("archive admission preserves its numeric command sequence as an exact operation", () => {
  const host = DocumentArchiveLoadHost.copying({ parent_pack: [], parent_spr: [], members: [] });
  host.step(() => 1);
  host.answer(1, { Done: { in_reply_to: 1 } });
  const poll = host.step(() => 2);
  expect(poll).toEqual({ kind: "send", seq: 2, command: { PollDocumentArchiveLoad: { seq: 2, operation: 1n } } });
  if (poll.kind !== "send") throw new Error("missing poll");
  expect(decodeAppCommand(encodeAppCommand(poll.command))).toEqual(poll.command);
  const frame = decodeAppFrame(encodeAppFrame({ DocumentArchiveLoad: { in_reply_to: 2, status: { operation: 1n, state: "ready", completed: 0, total: 0, ahead: 0, fault: [] } } }));
  expect(host.answer(2, frame).kind).toBe("status");
  expect(() => DocumentArchiveLoadHost.admitted(-1n)).toThrow();
  expect(() => DocumentArchiveLoadHost.admitted(1n << 64n)).toThrow();
  const invalid = DocumentArchiveLoadHost.copying({ parent_pack: [], parent_spr: [], members: [] });
  expect(() => invalid.step(() => Number.MAX_SAFE_INTEGER + 1)).toThrow();
});
