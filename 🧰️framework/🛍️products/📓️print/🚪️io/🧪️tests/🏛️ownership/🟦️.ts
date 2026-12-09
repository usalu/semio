/** 🏛️ Print chart codec boundary: the owners' own check against an ajv-evaluated JSON Schema.
 *
 * @see ./🥒️.feature
 */
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://🏛️ownership/🔣️.json";
const CODEC = /(?:mod (?:codec|sqlite|sqlite_native)|export .*Sqlite|impl .*Artifact(?:Dsl|Pack))/;
const OWNER = resolve(import.meta.dir, "../../..");

type Fixture = { readonly semanticOwners: readonly string[]; readonly ioOwners: readonly string[] };

/** 🧫️ The committed ownership fixture. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 📄️ The source text of every semantic owner. */
function sources(document: Fixture): Record<string, string> {
  return Object.fromEntries(document.semanticOwners.map((path) => [path, readFileSync(resolve(OWNER, path), "utf8")]));
}

/** 🎯️ The boundary as this repository states it: a codec pattern and a path rule. */
function subject(ctx: AdapterContext) {
  const document = fixture(ctx);
  return {
    projection: {
      semantic: Object.fromEntries(Object.entries(sources(document)).map(([path, text]) => [path, !CODEC.test(text)])),
      io: Object.fromEntries(document.ioOwners.map((path) => [path, path.split("/")[0] === "🚪️io" && /\.(?:rs|ts)$/.test(path) && existsSync(resolve(OWNER, path))])),
    },
  };
}

/** 🔮️ The same boundary as a JSON Schema that ajv evaluates. */
function oracle(ctx: AdapterContext) {
  const document = fixture(ctx);
  const semantic = new Ajv({ strict: true }).compile({ type: "string", not: { pattern: CODEC.source } });
  const io = new Ajv({ strict: true }).compile({ type: "string", pattern: "^🚪️io/.+\\.(?:rs|ts)$" });
  return {
    projection: {
      semantic: Object.fromEntries(Object.entries(sources(document)).map(([path, text]) => [path, semantic(text)])),
      io: Object.fromEntries(document.ioOwners.map((path) => [path, io(path) && existsSync(resolve(OWNER, path))])),
    },
  };
}

export default defineTestAdapter({ implementation: "typescript", scenarios: { "semantic-and-io-owners": { subject, oracle } } });
