/** ⏱️ Oracle of the fixture-work arithmetic: SQLite evaluates the row-scaled turn bound, the idle bound and the grant admission of the committed neutral limits.
 * @see https://sqlite.org/lang_expr.html
 * @see ./🥒️.feature */
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import Ajv2020 from "ajv/dist/2020.js";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

type Limits = { maximumRows: number; fixedTurns: number; turnsPerRow: number; maximumIdleTurns: number; cases: { rows: number; turns: number; idle: number }[]; rowLimits: { rows: number }[]; selectedClose: { copyBytes: number; capacityBytes: number; releaseBytes: number; depth: number }[] };

const LIMITS = "shared://⏱️work/🔣️.json";
const SCHEMA = "🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️schema/⏱️work/🔣️.json";

function limits(ctx: AdapterContext): Limits {
  const document = JSON.parse(new TextDecoder().decode(ctx.inputBytes(LIMITS))) as Limits;
  const schema = JSON.parse(readFileSync(join(ctx.repoRoot, SCHEMA), "utf8"));
  if (!new Ajv2020({ strict: true }).compile(schema)(document)) throw new Error(`${LIMITS} does not satisfy ${SCHEMA}`);
  return document;
}

function withDatabase<T>(run: (database: Database) => T): T {
  const database = new Database(":memory:");
  try {
    return run(database);
  } finally {
    database.close();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "turn-limits": {
      oracle: (ctx) => {
        const document = limits(ctx);
        return {
          projection: withDatabase((database) =>
            document.cases.map((row) => ({
              rows: row.rows,
              turns: row.turns,
              idle: row.idle,
              accepted: Boolean((database.query("SELECT ?1 < (?2 + ?3 * ?4) AND ?5 < ?6 AS accepted").get(row.turns, document.fixedTurns, row.rows, document.turnsPerRow, row.idle, document.maximumIdleTurns) as { accepted: number }).accepted),
            })),
          ),
        };
      },
    },
    "row-limits": {
      oracle: (ctx) => {
        const document = limits(ctx);
        return {
          projection: withDatabase((database) =>
            document.rowLimits.map((row) => ({
              rows: row.rows,
              maximum: (database.query("SELECT CASE WHEN ?1 <= ?2 THEN ?1 * ?3 + ?4 ELSE NULL END AS maximum").get(row.rows, document.maximumRows, document.turnsPerRow, document.fixedTurns) as { maximum: number | null }).maximum,
            })),
          ),
        };
      },
    },
    "selected-close": {
      oracle: (ctx) => {
        const document = limits(ctx);
        return {
          projection: withDatabase((database) =>
            document.selectedClose.map((row) => {
              const exact = [1, row.copyBytes, row.capacityBytes, row.releaseBytes, row.depth];
              const candidates = [exact, ...exact.map((_, axis) => exact.map((value, index) => (index === axis ? 0 : value)))];
              return {
                copyBytes: row.copyBytes,
                capacityBytes: row.capacityBytes,
                releaseBytes: row.releaseBytes,
                depth: row.depth,
                admitted: candidates.map((grant) => Boolean((database.query("SELECT ?1 > 0 AND ?2 >= ?6 AND ?3 >= ?7 AND ?4 >= ?8 AND ?5 >= ?9 AS accepted").get(...grant, row.copyBytes, row.capacityBytes, row.releaseBytes, row.depth) as { accepted: number }).accepted)),
              };
            }),
          ),
        };
      },
    },
  },
});
