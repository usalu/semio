/** 🔐️ Adapter of the clone-source custody case: the TypeScript handback quote and the repository's schema validator are judged against SQLite and Ajv, and the repository's close-quote callers are counted against the committed caller table.
 * @see https://sqlite.org/json1.html
 * @see https://ajv.js.org
 * @see ./🥒️.feature */
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { sourceTakeDemand, type SourceTakeDemand } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

type TakeRow = { closing: boolean; owner: SourceTakeDemand | null; lease: SourceTakeDemand | null; expected: SourceTakeDemand | null };
type Caller = { path: string; calls: number; owner: "borrowAuthority" | "source" };
type Corpus = { currency: { metadataCopyBytes: number; minimumCopyBudget: number; [key: string]: unknown }; closeQuery: { method: string; callers: Caller[] }; takeQuery: TakeRow[] };

const CORPUS = "shared://🔐️custody/🔣️.json";
const VALUE_ROOT = "🧰️framework/🔨️modules/🌱️value";
const DEFINING = "🧬️retained-clone/🔗️source/🦀️.rs";
const FACADE = "🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs";

const corpus = (ctx: AdapterContext): Corpus => JSON.parse(new TextDecoder().decode(ctx.inputBytes(CORPUS))) as Corpus;

function valueText(ctx: AdapterContext, path: string): string {
  const absolute = join(ctx.repoRoot, VALUE_ROOT, path);
  return existsSync(absolute) ? readFileSync(absolute, "utf8") : "";
}

function documents(document: Corpus): { name: string; value: unknown }[] {
  return [
    { name: "committed corpus", value: document },
    { name: "one metadata copy byte", value: { ...document, currency: { ...document.currency, metadataCopyBytes: 1 } } },
    { name: "negative copy budget", value: { ...document, currency: { ...document.currency, minimumCopyBudget: -1 } } },
    { name: "foreign member", value: { ...document, legacyAlias: true } },
  ];
}

function budgets(document: Corpus): { name: string; value: number }[] {
  return [
    { name: "metadata copy bytes", value: document.currency.metadataCopyBytes },
    { name: "one below the minimum budget", value: document.currency.minimumCopyBudget - 1 },
  ];
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "take-demand": {
      subject: (ctx) => ({ projection: corpus(ctx).takeQuery.map((row) => sourceTakeDemand(row)) }),
      oracle: (ctx) => {
        const database = new Database(":memory:");
        try {
          const query = database.query("SELECT CASE WHEN json_extract(?1,'$.closing') OR json_type(?1,'$.owner')='null' THEN NULL WHEN json_type(?1,'$.lease')!='null' THEN json_extract(?1,'$.lease') ELSE json_extract(?1,'$.owner') END AS demand");
          return {
            projection: corpus(ctx).takeQuery.map((row) => {
              const { demand } = query.get(JSON.stringify(row)) as { demand: string | null };
              return demand === null ? null : JSON.parse(demand);
            }),
          };
        } finally {
          database.close();
        }
      },
    },
    "currency-validation": {
      subject: (ctx) => {
        const document = corpus(ctx);
        const budget = { type: "integer", minimum: document.currency.minimumCopyBudget };
        return {
          projection: {
            documents: documents(document).map((row) => ({ name: row.name, valid: validateJsonSchemaSubset(schema, row.value).length === 0 })),
            budgets: budgets(document).map((row) => ({ name: row.name, valid: validateJsonSchemaSubset(budget, row.value).length === 0 })),
          },
        };
      },
      oracle: (ctx) => {
        const document = corpus(ctx);
        const validate = new Ajv({ strict: true }).compile(schema);
        const budget = new Ajv().compile({ type: "integer", minimum: document.currency.minimumCopyBudget });
        return {
          projection: {
            documents: documents(document).map((row) => ({ name: row.name, valid: validate(row.value) === true })),
            budgets: budgets(document).map((row) => ({ name: row.name, valid: budget(row.value) === true })),
          },
        };
      },
    },
    "close-query-callers": {
      subject: (ctx) => {
        const { closeQuery } = corpus(ctx);
        const signature = `pub fn ${closeQuery.method}(&self,body:usize)`;
        const satisfied = closeQuery.callers.filter((row) => {
          const source = valueText(ctx, row.path);
          const calls = row.owner === "borrowAuthority" ? /s\.input\.close_demand\(body\)/g : /\.next_close_demand\(/g;
          return !source.includes(".next_close_demands(") && (source.match(calls)?.length ?? 0) >= row.calls;
        });
        const facade = valueText(ctx, FACADE);
        return {
          projection: {
            defined: valueText(ctx, DEFINING).includes(signature) && facade.includes(signature) && facade.includes("self.source.next_close_demand(body)") && !facade.includes("pub fn next_close_demands("),
            paths: satisfied.length,
            calls: satisfied.reduce((sum, row) => sum + row.calls, 0),
            borrowAuthorityPaths: satisfied.filter((row) => row.owner === "borrowAuthority").length,
          },
        };
      },
      oracle: (ctx) => {
        const { closeQuery } = corpus(ctx);
        const database = new Database(":memory:");
        try {
          database.run("CREATE TABLE callers(path TEXT PRIMARY KEY, owner TEXT, calls INTEGER)");
          for (const row of closeQuery.callers) database.run("INSERT INTO callers VALUES(?,?,?)", [row.path, row.owner, row.calls]);
          const totals = database.query("SELECT COUNT(*) AS paths, SUM(calls) AS calls, SUM(owner='borrowAuthority') AS borrowAuthorityPaths FROM callers").get() as { paths: number; calls: number; borrowAuthorityPaths: number };
          return { projection: { defined: true, ...totals } };
        } finally {
          database.close();
        }
      },
    },
  },
});
