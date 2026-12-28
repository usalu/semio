/** 🙋️ A page waits for shipped content as long as its delivery runs, and gives up otherwise. */
import { expect, test } from "bun:test";
import { BLOB_WANT_CHANNEL, fetchWantedBlobBytes, type BlobWantMessage } from "../🟦️.ts";

const HASH = "ab".repeat(32);

async function ask(replies: readonly Readonly<{ kind: BlobWantMessage["kind"]; after: number }>[]): Promise<Uint8Array | undefined> {
  const worker = new BroadcastChannel(BLOB_WANT_CHANNEL);
  let stored: Uint8Array | undefined;
  const pending: ReturnType<typeof setTimeout>[] = [];
  worker.onmessage = ({ data }: MessageEvent<BlobWantMessage>) => {
    if (data.kind !== "want") return;
    for (const { kind, after } of replies) {
      pending.push(setTimeout(() => {
        if (kind === "have") stored = Uint8Array.of(7);
        worker.postMessage({ kind, hash: data.hash } satisfies BlobWantMessage);
      }, after));
    }
  };
  try {
    return await fetchWantedBlobBytes(HASH, async () => stored, { want: 60, coming: 2_000 });
  } finally {
    for (const timer of pending) clearTimeout(timer);
    worker.close();
  }
}

test("a delivery announced as coming is waited for past the hub deadline", async () => {
  expect(await ask([{ kind: "coming", after: 0 }, { kind: "have", after: 200 }])).toEqual(Uint8Array.of(7));
});

test("an unannounced blob is given up at the hub deadline and a failed delivery at once", async () => {
  expect(await ask([{ kind: "have", after: 200 }])).toBeUndefined();
  expect(await ask([{ kind: "coming", after: 0 }, { kind: "gone", after: 10 }])).toBeUndefined();
});
