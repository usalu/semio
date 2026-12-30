/** 🧪️ The shared command-size vectors: a document archive up to its ceiling is admitted, every other command stays at the answer budget. */
import { expect, test } from "bun:test";
import { ACTOR_BYTE_PAGE_BYTES } from "../../../📃️page/🟦️.ts";
import { shardCommandMaximumPages } from "../../📜️wire/🟦️.ts";
import vectors from "./🗃️archive.json";

test("🗃️ whatever may be saved can be sent for loading", () => {
  for (const { kind, bytes, admitted } of vectors.rows) expect([kind, bytes, Math.ceil(bytes / ACTOR_BYTE_PAGE_BYTES) <= shardCommandMaximumPages(kind)]).toEqual([kind, bytes, admitted]);
});
