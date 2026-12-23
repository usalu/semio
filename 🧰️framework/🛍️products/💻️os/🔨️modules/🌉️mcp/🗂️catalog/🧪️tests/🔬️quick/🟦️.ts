/** 📋️ AJV twin of the Rust law `clipboard_verbs_publish_their_typed_payload_and_never_need_a_persons_clipboard`: the clipboard
 * fragment schema the gateway publishes judges every fragment of the language-agnostic fixture as written. */
import Ajv from "ajv";
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));

/** ⚖️ Answers how many fragment cases AJV judged. */
export function clipboardFragmentOracle(): number {
  const fixture = read("../🧫️fixtures/📋️clipboard-capabilities/🔣️.json");
  const validate = new Ajv({ strict: true }).compile(read("../../../../../../../🔨️modules/🎠️kernel/📋️clipboard/🧬️schema/📋️fragment/🔣️.json"));
  for (const { name, value, valid } of fixture.fragments) assert.equal(validate(value), valid, name);
  return fixture.fragments.length;
}

if (import.meta.main) console.log(`clipboard-fragment-oracle cases=${clipboardFragmentOracle()}`);
