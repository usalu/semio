import { expect,test } from "bun:test";
import { Buffer } from "node:buffer";
import law from "./draw-archive-read-bounds.json";
import { ArchiveTransfer } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts";
import { ChannelLifecycle } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🔌️channel-lifecycle/🟦️.ts";
import { DocumentPackCache } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📦️document-pack-cache/🟦️.ts";
import type { ReplyLedger } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📮️reply-ledger/🟦️.ts";

test("document archive read preserves packed bytes and its separately owned cache", async () => {
  const parent = Buffer.alloc(law.parentBytes,law.fill);
  const member = Buffer.alloc(law.memberBytes,law.fill);
  const reference = { artifact_id:"artifact",artifact_kind:"drawing",standard:"1",subset:"any" };
  const frame = {
    DocumentArchive:{in_reply_to:13,archive:{
      parent_pack:parent,parent_spr:law.spr,
      members:[{ordinal:0,reference,owner:{parent:reference,slot:"layers",child_id:"image"},envelope_pack:member}],
    }},
  };
  const ledger = {
    nextSeq:()=>13,
    async send(command: unknown) {
      expect(command).toEqual({ReadDocumentArchive:{seq:13}});
      return [frame];
    },
  } as unknown as ReplyLedger;
  const cache = new DocumentPackCache(new ChannelLifecycle());
  const output = await new ArchiveTransfer(ledger,cache,"draw").read();
  expect(output.parent_pack).toBeInstanceOf(Uint8Array);
  expect(output.parent_spr).toBeInstanceOf(Uint8Array);
  expect(output.members[0]?.envelope_pack).toBeInstanceOf(Uint8Array);
  expect(Buffer.from(output.parent_pack).equals(parent)).toBe(true);
  expect(Buffer.from(output.parent_spr).equals(Buffer.from(law.spr))).toBe(true);
  expect(Buffer.from(output.members[0]!.envelope_pack).equals(member)).toBe(true);
  (output.parent_pack as Uint8Array)[0]=law.mutatingByte;
  (output.members[0]!.envelope_pack as Uint8Array)[0]=law.mutatingByte;
  expect(cache.documentPack()?.pack[0]).toBe(law.fill);
  expect(parent[0]).toBe(law.fill);
  expect(member[0]).toBe(law.fill);
});

import { AppChannelClient } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts";
import { AppChannelRequestSequence } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { encodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import type { AppFrameValue } from "@semio-tech/framework/wire-contracts";
import type { TurnOutcome } from "@semio-tech/framework";

test("paired archive read requires one bounded roster from its own sequence", async () => {
  const marker = { Media: { in_reply_to: 13, port: "semio.document-archive.blob-roster", descriptor: [], data: [83, 66, 82, 49, 0, 0] } };
  const frame = { DocumentArchive: { in_reply_to: 13, archive: { parent_pack: [7], parent_spr: [8], members: [] } } };
  const foreign = { Media: { ...marker.Media, in_reply_to: 12, data: [9] } };
  const read = async (frames: AppFrameValue[]) => {
    let sink!: ReadableStreamDefaultController<TurnOutcome>;
    const outcomes = new ReadableStream<TurnOutcome>({ start(controller) { sink = controller; } });
    const port = {
      outcomes,
      enqueue(instanceId: number) {
        sink.enqueue({ instanceId, frames: frames.map(encodeAppFrame) });
        sink.close();
      },
    };
    const channel = new AppChannelClient(port, new AppChannelRequestSequence(12), 19, "draw");
    try { return await channel.readDocumentArchiveReadback(); } finally { channel.dispose(); }
  };
  const readback = await read([foreign, frame, marker]);
  expect([...readback.blob_roster]).toEqual(marker.Media.data);
  expect([...readback.archive.parent_pack]).toEqual([7]);
  await expect(read([frame, foreign])).rejects.toThrow("archive.blob-roster.missing-receipt");
  await expect(read([frame, marker, marker])).rejects.toThrow("archive.blob-roster.duplicate-receipt");
  await expect(read([frame, { Media: { ...marker.Media, descriptor: [1] } }])).rejects.toThrow("archive.blob-roster.receipt");
});
