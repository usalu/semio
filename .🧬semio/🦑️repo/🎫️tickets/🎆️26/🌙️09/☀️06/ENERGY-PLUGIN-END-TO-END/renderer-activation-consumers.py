"""🪢️ Prepare exact current consumer tests with only module paths redirected in isolation."""
from pathlib import Path
HERE=Path(__file__).parent
ROOT=Path.cwd()
ENGINE=ROOT/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
SOURCE=ENGINE/"🧵️request-activation/🧪️.test.ts"
OWNER=ENGINE/"🧵️request-activation/🟦️.ts"
out=HERE/"🗑️generated/activation-reconcile/consumers.test.ts"
text=SOURCE.read_text()
text=text.replace('import("../', 'import("'+str(ENGINE)+'/')
prefix='''import { afterAll, expect, mock } from "bun:test";
import * as draft from "./🟦️.ts";
let actorBindings = 0, trustBindings = 0;
class ObservedActivation extends draft.SharedRequestActivation {
  constructor(start, cancel) { super(start, cancel); actorBindings++; }
}
const observedTrust = signal => { trustBindings++; return draft.trustCapturedRequest(signal); };
mock.module('''+repr(str(OWNER))+''', () => ({ ...draft, SharedRequestActivation: ObservedActivation, trustCapturedRequest: observedTrust }));
afterAll(() => { expect(actorBindings).toBeGreaterThan(0); expect(trustBindings).toBeGreaterThan(0); console.log("draft bindings", actorBindings, trustBindings); });
'''
out.write_text(prefix+text)
print("PASS prepared exact current test bodies, with consumer imports and activation binding redirected")
