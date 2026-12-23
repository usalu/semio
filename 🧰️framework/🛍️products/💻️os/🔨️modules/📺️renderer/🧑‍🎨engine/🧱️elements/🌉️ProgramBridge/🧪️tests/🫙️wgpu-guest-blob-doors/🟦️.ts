/** 🧪️ The guest blob door fixture through the browser host: every raised load is answered on its own, with a fault for an
 * address that is nowhere. */
import { expect, test } from "bun:test";

import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { answerGuestBlob } from "../../../🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("every raised blob load of a door gets exactly one answer", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  for (const row of fixture.doors) {
    const answers = await Promise.all(Array.from({ length: row.raised }, (_, index) => answerGuestBlob(store, "guest:door", { tag: "blob-load", val: { req: BigInt(index + 1), params: { hash: "0".repeat(64) } } })));
    expect(answers.map(answer => "fault" in answer)).toEqual(Array.from({ length: row.raised }, () => true));
  }
});
