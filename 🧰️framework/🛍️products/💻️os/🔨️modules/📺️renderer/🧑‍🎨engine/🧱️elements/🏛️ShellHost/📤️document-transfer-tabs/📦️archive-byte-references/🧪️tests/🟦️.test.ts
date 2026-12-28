import { expect, test } from "bun:test";
import Ajv from "ajv";
import { inspectPortableArchiveV1, PortableArchiveReadbackErrorV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

const phaseSequence = new Ajv().compile({ type: "array", items: { enum: ["create", "load", "progress", "destroy"] }, uniqueItems: true });
const archive = { parent_pack: Uint8Array.of(1), parent_spr: Uint8Array.of(2), members: [] };

test.each(cases)("$id", async ({ fault, expected }) => {
  const calls: string[] = [];
  const task = new AbortController();
  if (fault === "early") task.abort();
  const handle = {
    createApp: async (app: string) => {
      expect(app).toBe("rewriting");
      calls.push("create");
      return 37;
    },
    loadAppDocumentArchive: async (instance: number, input: unknown, signal: AbortSignal | undefined, progress?: (status: { completed: number; total: number }) => void) => {
      expect(instance).toBe(37);
      expect(input).toBe(archive);
      expect(signal).toBe(task.signal);
      calls.push("load");
      if (fault === "refused") throw Error("history limit");
      progress?.({ completed: 8, total: 10 });
      if (fault === "cancel") task.abort();
    },
    destroyApp: async (instance: number) => {
      expect(instance).toBe(37);
      calls.push("destroy");
    },
    readDecodedState: async () => { throw Error("Unexpected byte file lookup"); },
  };
  const expectedFault = fault === "refused" ? PortableArchiveReadbackErrorV1 : DOMException;
  const outcome = inspectPortableArchiveV1(handle, { id: "rewriting" }, archive, { signal: task.signal, progress: (completed, total) => {
    expect([completed, total]).toEqual([8, 10]);
    calls.push("progress");
  } });
  if (fault === null) expect(await outcome).toEqual([]);
  else await expect(outcome).rejects.toBeInstanceOf(expectedFault);
  expect(phaseSequence(calls)).toBe(true);
  expect(calls).toEqual(expected);
});
