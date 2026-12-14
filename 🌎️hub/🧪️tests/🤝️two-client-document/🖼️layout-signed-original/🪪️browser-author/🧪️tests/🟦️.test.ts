import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { bindSignedLayoutBrowserAuthorV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const schema = {
  type: "object",
  additionalProperties: false,
  required: ["version", "cases"],
  properties: {
    version: { const: 1 },
    cases: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["mutation", "accepted"],
        properties: {
          mutation: { enum: ["none","initial-external","initial-expired","grant-refused","foreign-space","foreign-principal","wrong-role","duplicate-grant","renewal-foreign","renewal-reused","renewal-expired"] },
          accepted: { type: "boolean" },
        },
      },
    },
  },
};

test("the verified browser author must receive the exact document space grant before renewal", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const { mutation, accepted } of fixture.cases) {
      const now = Date.now();
      const email = "layout-relay@bootstrap.invalid";
      const token = (digit: string) => `session.v1.${digit.repeat(32)}.${digit.repeat(64)}`;
      const initial = token("a");
      const renewed = token("b");
      const events: string[] = [];
      const bound = await bindSignedLayoutBrowserAuthorV1("private-layout", {
        issue: async sequence => {
          events.push(`issue-${sequence}`);
          return sequence === 2 || mutation === "renewal-reused" ? initial : renewed;
        },
        readSession: async read => {
          const first = events.at(-1) === "issue-2";
          events.push(first ? "verify-initial" : "verify-renewed");
          return {
            status: 200,
            body: JSON.stringify({
              schema: "semio.directory.session-authority.v1",
              sessionBindingSha256: (read === initial ? "a" : "b").repeat(64),
              authorizationGeneration: first ? 1 : 2,
              userId: !first && mutation === "renewal-foreign" ? "another-user" : "relay-user",
              email,
              displayName: "Layout Browser",
              expiresAt: mutation === (first ? "initial-expired" : "renewal-expired") ? now - 1 : now + 60_000,
              sessionKind: first && mutation === "initial-external" ? "external" : "development-local",
            }),
          };
        },
        grantAuthor: async requestedEmail => {
          events.push("grant");
          expect(requestedEmail).toBe(email);
          const member = { body: {
            kind: "member.upserted",
            spaceId: mutation === "foreign-space" ? "another-space" : "private-layout",
            userId: mutation === "foreign-principal" ? "another-user" : "relay-user",
            role: mutation === "wrong-role" ? "viewer" : "author",
          } };
          return {
            status: mutation === "grant-refused" ? 403 : 202,
            json: { events: mutation === "duplicate-grant" ? [member, member] : [member] },
          };
        },
      }).catch(() => undefined);
      const oracle = Boolean(db.query("select ?1 = 'none'").values(mutation)[0]![0]);
      expect(oracle, mutation).toBe(accepted);
      expect(bound?.token === renewed, mutation).toBe(oracle);
      if (oracle) {
        expect(bound).toEqual({ token: renewed, userId: "relay-user", expiresAt: now + 60_000 });
        expect(events).toEqual(["issue-2", "verify-initial", "grant", "issue-3", "verify-renewed"]);
      }
      if (mutation.startsWith("initial-")) expect(events).toEqual(["issue-2", "verify-initial"]);
      if (["grant-refused", "foreign-space", "foreign-principal", "wrong-role", "duplicate-grant"].includes(mutation)) {
        expect(events).toEqual(["issue-2", "verify-initial", "grant"]);
      }
    }
  } finally {
    db.close();
  }
});
