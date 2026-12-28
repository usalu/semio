/** 🧪️ The host joins and lists the files the way the guest splits them: the same fixture as the Rust test. */
import { describe, expect, test } from "bun:test";
import { sendNaturalFilesToActionV1, type NaturalFileEntryV1 } from "../../../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import law from "../../🧫️fixtures/🔣️.json";

describe("batch natural file source", () => {
  for (const row of law.lists.filter((list) => list.files.every((file) => file.content.length > 0))) {
    test(row.id, async () => {
      const sent: { bytes: string; files: readonly NaturalFileEntryV1[] }[] = [];
      const maximumBytes = row.files.reduce((total, file) => total + file.content.length, 0);
      await sendNaturalFilesToActionV1({
        spec: { accept: [".txt"], mediaType: "text/plain", maximumBytes, maximumCount: row.files.length },
        actionId: "importTest",
        args: new Uint8Array(),
        batchArgs: (files) => new TextEncoder().encode(JSON.stringify(files)),
        instanceId: 1,
        send: async (_instance, _codec, action, file) => {
          sent.push({ bytes: await (file as Blob).text(), files: JSON.parse(new TextDecoder().decode(action.args)) });
        },
        files: row.files.map((file) => new File([file.content], file.name, { type: file.mediaType })),
        track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
        notify: () => {},
        word: () => {
          throw new Error("no notice expected");
        },
        show: () => {},
        current: () => true,
      });
      expect(sent).toHaveLength(1);
      expect(sent[0]!.bytes).toBe(row.files.map((file) => file.content).join(""));
      expect(sent[0]!.files.map((file) => [file.name, file.byteLength])).toEqual(row.files.map((file) => [file.name, new TextEncoder().encode(file.content).length]));
    });
  }
});
