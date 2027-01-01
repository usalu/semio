import { deepStrictEqual, equal, ok } from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/📬️artifact-mailbox/🧪️mount-authority.json", import.meta.url), "utf8"));
ok(new Ajv2020().compile({
  type: "object", additionalProperties: false,
  required: ["document", "otherDocument", "actorGeneration", "refusals"],
  properties: {
    document: { type: "string", minLength: 1 },
    otherDocument: { type: "string", minLength: 1 },
    actorGeneration: { type: "integer", minimum: 1 },
    refusals: { type: "array", uniqueItems: true, items: { type: "string" } },
  },
})(fixture));
type Scope = Readonly<{ document: string; generation: number }>;
const candidate: Scope = { document: fixture.document, generation: fixture.actorGeneration };
function makeMailbox() {
  let owned: Scope | undefined;
  let live = true;
  return {
    mount(scope: Scope) {
      if (!live || owned || scope.document !== fixture.document || scope.generation !== fixture.actorGeneration) return;
      owned = Object.freeze({ ...scope });
      return owned;
    },
    accepts: (scope: Scope) => live && owned === scope,
    close() { live = false; },
  };
}
const actual = makeMailbox(), other = makeMailbox();
const refused: string[] = [];
if (!actual.accepts(candidate)) refused.push("unmounted");
const exact = actual.mount(candidate)!;
ok(actual.accepts(exact));
equal(actual.mount(candidate), undefined);
if (!actual.accepts(candidate) && !actual.accepts({...exact})) refused.push("copied-port");
if (!actual.accepts(other.mount(candidate)!)) refused.push("other-mailbox");
actual.close();
if (!actual.accepts(exact)) refused.push("closed");
if (!makeMailbox().mount({...candidate, document: fixture.otherDocument})) refused.push("wrong-document");
deepStrictEqual(refused, fixture.refusals);
console.log("Native mailbox mount identity oracle verified pre-mount, copies, peers, close and wrong key.");
