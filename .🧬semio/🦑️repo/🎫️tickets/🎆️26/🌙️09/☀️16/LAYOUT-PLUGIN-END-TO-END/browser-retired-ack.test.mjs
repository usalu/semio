import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { test } from "node:test";

async function production(path, exports, imports = {}) {
  const source = readFileSync(path, "utf8").replace(/^import .*;\s*$/gm, "");
  const body = stripTypeScriptTypes(source.replaceAll("import.meta", "({})"), { mode: "transform" }).replace(/^export /gm, "");
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  return AsyncFunction(...Object.keys(imports), body + "\nreturn {" + exports.join(",") + "};")(...Object.values(imports));
}

const lifetime = await production("🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts", ["actorInstanceLifetimeEquals", "actorInstanceCloseReceiptMatches"]);
const wire = await production("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts", [
  "DOCUMENT_BROWSER_ACTOR_RENDER_TURN_LIMIT", "browserActorCloseReceipt", "browserActorRecord",
  "browserActorTurnResult", "wipeBrowserActorValue",
], {
  ...lifetime,
  parseColdDocumentPairLifetime: value => value,
  BROWSER_ACTOR_CHILD_LIMITS: { outputBytes: 65_536 },
  measureChildValue: () => ({ transfers: [] }),
});
const { ReservationGuestRetirement } = await production("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/♻️guest-retirement/🟦️.ts", ["ReservationGuestRetirement"], { ...lifetime, ...wire });
const { terminalCases } = JSON.parse(readFileSync(new URL("./browser-retired-ack.json", import.meta.url), "utf8"));

for (const row of terminalCases) {
  test("Browser Original retirement ACK " + row.name, async () => {
    const child = {}, binding = {}, generation = 9n;
    const owner = { activationGeneration: 4n, instanceId: 7, guestLifetime: 8n };
    const seen = [];
    const receipt = (tag, generation = 3n) => ({ tag, val: { lifetime: { ...owner }, requestSequence: 2n, closeGeneration: generation } });
    const output = (status, lifecycleReceipt, effects = []) => ({ status: { tag: status }, lifecycleReceipt, effects });
    const hub = {
      session: { child, lifetime: owner },
      lanes: { invokePoll: async (target, events, command, retained, closing) => {
        assert.equal(target, child);
        assert.equal(command, null);
        assert.equal(closing, true);
        retained();
        seen.push(events[0]?.tag);
        switch (seen.length) {
          case 1: return output("more-work", receipt("accepted"));
          case 2: return output("more-work", null, [{ tag: "document-original-abandon" }]);
          case 3: return output("more-work", receipt("retired"), [{ tag: "host-request-completion-ack" }]);
          default: {
            const reply = row.turns[seen.length - 4];
            assert.ok(reply, "retirement exceeded the fixture's remaining turns");
            return output(reply.status, reply.receipt ? receipt("retired", reply.receipt === "foreign" ? 4n : 3n) : null);
          }
        }
      } },
      patches: { captureUiPatch: () => null },
      originals: {
        handle: async (_, authority) => {
          assert.deepEqual(authority, { child, binding, generation });
          return { tag: "document-original-completed" };
        },
        settleCompletion: (_, target, retained, authority) => {
          retained();
          assert.equal(target, child);
          assert.deepEqual(authority, { child, binding, generation });
        },
      },
    };
    assert.equal(await new ReservationGuestRetirement(hub).retireGuest(child, owner, binding, generation), row.expected);
    assert.deepEqual(seen, ["instance-close", "instance-lifecycle-ack", "document-original-completed", "instance-lifecycle-ack", ...Array(row.turns.length - 1).fill(undefined)]);
  });
}
