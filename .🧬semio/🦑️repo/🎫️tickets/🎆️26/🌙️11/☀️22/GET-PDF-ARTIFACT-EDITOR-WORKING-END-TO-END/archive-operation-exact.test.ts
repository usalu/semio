import { test, expect } from "bun:test";
import { encodeAppCommand, decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { encodeAppFrame, decodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import { DocumentArchiveLoadHost } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
test("archive operations preserve adjacent u64 identities and small operations", () => {
  for (const operation of [7n, (1n << 62n) + 1n, (1n << 62n) + 2n]) {
    const command: any = { PollDocumentArchiveLoad: { seq: 5, operation } };
    for (const kind of ["PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]) {
      const value: any = { [kind]: { seq: 5, operation } };
      expect(decodeAppCommand(encodeAppCommand(value))).toEqual(value);
    }
    const frame: any = { DocumentArchiveLoad: { in_reply_to: 5, status: { operation, state: "running", completed: 1, total: 2, ahead: 0, fault: [] } } };
    expect(decodeAppFrame(encodeAppFrame(frame))).toEqual(frame);
    const host = DocumentArchiveLoadHost.admitted(operation);
    expect(host.step(() => 5)).toEqual({ kind: "send", seq: 5, command });
    expect(host.answer(5, frame).kind).toBe("status");
  }
});
