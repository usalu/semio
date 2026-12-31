/** 🧪️ Replays folder custody and publish races against the browser driver. */
import { expect, test } from "bun:test";
import type { FolderArchiveLoadReplyV1, FolderArchiveLoadRequestV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts";
import { FolderArchiveTransferErrorV1, transferFolderArchiveV1, type FolderArchiveSourceV1 } from "../🟦️.ts";
import nativePublish from "../../../🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/📎️local-folders/🔣️cancel.json";
import cases from "./🔣️.json";

const activation = BigInt(cases.activation), lifetime = BigInt(cases.lifetime), sequence = BigInt(cases.sequence);
const source = (length = 6, current = true): FolderArchiveSourceV1 => ({
  document: "synthetic-document",
  schema: "remodeling.scene",
  seal: { bytes: length, sha256: new Uint8Array(32) },
  read: async (_offset, extent) => new Uint8Array(extent),
  current: async () => current,
});

function staged(
  archive: FolderArchiveSourceV1,
  driver: (request: FolderArchiveLoadRequestV1, stop: AbortController) => FolderArchiveLoadReplyV1,
) {
  const stop = new AbortController();
  const actions: string[] = [], frontiers: number[] = [];
  const result = transferFolderArchiveV1(cases.instance, sequence, archive, stop.signal, {
    exchange: async (request) => {
      actions.push(request.action.kind);
      expect(request.key).toEqual({ instance: cases.instance, sequence,
        activation: request.action.kind === "begin" ? 0n : activation,
        lifetime: request.action.kind === "begin" ? 0n : lifetime });
      return driver(request, stop);
    },
    yieldTurn: async () => {},
  }, received => frontiers.push(received));
  return { actions, frontiers, result };
}

const answer = (request: FolderArchiveLoadRequestV1): FolderArchiveLoadReplyV1 => {
  switch (request.action.kind) {
    case "begin": return { kind: "admitted", activation, lifetime };
    case "page": return { kind: "received", through: request.action.offset + request.action.bytes.length };
    case "finish": return { kind: "verified" };
    case "publish": return { kind: "submitted" };
    case "cancel": return { kind: "closed" };
  }
};

test("forwards bounded pages and returns the exact operation after submission", async () => {
  const { actions, frontiers, result } = staged(source(cases.extent), answer);
  expect(await result).toBe(BigInt(cases.operation));
  expect(actions).toEqual(["begin", "page", "page", "finish", "publish"]);
  expect(frontiers).toEqual(cases.frontiers);
});

test("cancelling after a pending Begin leaves no admitted custody", async () => {
  const { actions, result } = staged(source(), (_request, stop) => {
    stop.abort();
    return { kind: "pending" };
  });
  await expect(result).rejects.toMatchObject({ publishStarted: false, custodyUnresolved: false });
  expect(actions).toEqual(cases.cancelAfterPendingBegin);
});

test("cancelling page delivery closes the original lifetime", async () => {
  const { actions, result } = staged(source(), (request, stop) => {
    if (request.action.kind === "page") stop.abort();
    return answer(request);
  });
  await expect(result).rejects.toBeInstanceOf(FolderArchiveTransferErrorV1);
  await expect(result).rejects.toMatchObject({ publishStarted: false, custodyUnresolved: false });
  expect(actions).toEqual(cases.cancelAfterAcceptedPage);
});

test("a replaced source closes without entering publication", async () => {
  const { actions, result } = staged(source(6, false), answer);
  await expect(result).rejects.toMatchObject({ publishStarted: false, custodyUnresolved: false });
  expect(actions).toEqual(cases.replaceBeforePublish);
});

test("cancellation during pending publication leaves the operation available for terminal polling", async () => {
  let first = true;
  const { actions, result } = staged(source(), (request, stop) => {
    if (request.action.kind === "publish" && first && nativePublish.cancelAfterFirstPublish) {
      first = false;
      stop.abort();
      return { kind: "pending" };
    }
    return answer(request);
  });
  expect(await result).toBe(BigInt(cases.operation));
  expect(actions).toEqual(nativePublish.expected);
});

for (const row of cases.publishRefusals) {
  test(`a publication refusal with pending=${row.pending} and closed=${row.cancelCloses} reports exact custody`, async () => {
    let offered = false;
    const { actions, result } = staged(source(), request => {
      if (request.action.kind === "cancel") return row.cancelCloses ? answer(request) : { kind: "refused" };
      if (request.action.kind !== "publish") return answer(request);
      if (row.pending && !offered) {
        offered = true;
        return { kind: "pending" };
      }
      return { kind: "refused" };
    });
    await expect(result).rejects.toMatchObject({
      publishStarted: true,
      custodyUnresolved: row.unresolved,
      cause: { message: "folder-archive.publish-refused" },
    });
    expect(actions).toEqual(row.actions);
  });
}

for (const row of cases.pageErrors) {
  test(`invalid page response (${row.reply.kind}) reports its extent and retires before publication`, async () => {
    const { actions, result } = staged(source(row.extent), request =>
      request.action.kind !== "page" ? answer(request)
        : row.reply.kind === "received" ? { kind: "received", through: row.reply.through! } : { kind: "refused" });
    await expect(result).rejects.toMatchObject({
      publishStarted: false,
      custodyUnresolved: false,
      cause: { message: row.cause },
    });
    expect(actions).toEqual(cases.cancelAfterAcceptedPage);
  });
}
