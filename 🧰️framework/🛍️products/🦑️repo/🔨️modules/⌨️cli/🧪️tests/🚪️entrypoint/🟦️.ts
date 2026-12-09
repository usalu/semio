/** 🚪️ Oracle adapter of the entrypoint case: SQLite reads the route table as recursive SQL over the JSON argument vector of every committed vector.
 *
 * @see ./🥒️.feature
 * @see https://sqlite.org/lang_with.html
 */
import { Database } from "bun:sqlite";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const VECTORS = "shared://🚪️entrypoint/🔣️.json";

type Plan = { readonly kind: string; readonly arguments: readonly string[] };
type Vector = { readonly id: string; readonly argv: readonly string[]; readonly kind: string; readonly arguments: readonly string[]; readonly native?: Plan };
type Fixture = {
  readonly buildVerbs: readonly string[];
  readonly dashboardArguments: readonly string[];
  readonly journeysArguments: readonly string[];
  readonly workspaceCommands: readonly string[];
  readonly scriptExtensions: readonly string[];
  readonly vectors: readonly Vector[];
};

const PORT_OPTIONS = "'--language','--workers','--graph-policy','--tool','--repo'";
const HEAD = `WITH RECURSIVE a AS (SELECT key i,value FROM json_each(?1)), prefixes(i) AS (SELECT 0 UNION ALL SELECT prefixes.i+CASE WHEN a.value IN (${PORT_OPTIONS}) THEN 2 ELSE 1 END FROM prefixes JOIN a ON a.i=prefixes.i WHERE a.value IN (${PORT_OPTIONS}) OR a.value LIKE '--language=%' OR a.value LIKE '--workers=%' OR a.value LIKE '--graph-policy=%' OR a.value LIKE '--tool=%' OR a.value LIKE '--repo=%' OR a.value LIKE '--service=%'), head AS (SELECT i,value FROM a WHERE i=(SELECT MAX(i) FROM prefixes))`;
const TEST_ROUTE = `${HEAD},
  tokens(i, literal) AS (
    SELECT head.i+1, 0 FROM head WHERE head.value='test'
    UNION ALL
    SELECT t.i + CASE WHEN NOT t.literal AND a.value IN ('--language','--workers','--graph-policy','--tool') THEN 2 ELSE 1 END,
           t.literal OR a.value='--'
      FROM tokens t JOIN a ON a.i=t.i
  ), operands AS (
    SELECT a.value, t.literal,
      CASE WHEN t.literal THEN 'operand'
           WHEN a.value='--' THEN 'boundary'
           WHEN a.value IN ('--json','--bail','--local','--remote-only') THEN 'option'
           WHEN a.value IN ('--language','--workers','--graph-policy','--tool')
             THEN CASE WHEN EXISTS (SELECT 1 FROM a following WHERE following.i=a.i+1) THEN 'option' ELSE 'invalid' END
           WHEN a.value GLOB '--language=*' OR a.value GLOB '--workers=*' OR a.value GLOB '--graph-policy=*' OR a.value GLOB '--tool=*' THEN 'option'
           ELSE 'operand' END AS kind
      FROM tokens t JOIN a ON t.i=a.i
  ) SELECT head.i FROM head WHERE head.value='test' AND (
    EXISTS (SELECT 1 FROM a flag WHERE flag.i>head.i AND flag.value IN ('--dry-run','--affected')
            AND NOT EXISTS (SELECT 1 FROM a boundary WHERE boundary.i<flag.i AND boundary.value='--'))
    OR (NOT EXISTS (SELECT 1 FROM operands WHERE kind='invalid' OR (kind='operand' AND
          (value='' OR instr(value,'://') OR (NOT literal AND value GLOB '-*'))))
        AND EXISTS (SELECT 1 FROM operands WHERE kind='boundary' OR (kind='operand' AND
          (instr(value,'/') OR instr(value,char(92)) OR instr(value,'.')))))
  )`;
const SELECTED = `${HEAD} SELECT CASE WHEN json_extract(?1,'$[0]')='dev' AND json_extract(?1,'$[1]')='mcp' AND json_extract(?1,'$[2]')='stdio' AND json_extract(?1,'$[3]')='os' THEN 'workspace' WHEN json_extract(?1,'$[0]')='--tool' OR json_extract(?1,'$[0]') LIKE '--tool=%' OR json_extract(?1,'$[0]') LIKE '--service=%' THEN 'build' WHEN (SELECT value FROM head)='mcp' AND NOT EXISTS (SELECT 1 FROM a WHERE i<(SELECT i FROM head) AND (value='--language' OR value LIKE '--language=%')) THEN 'mcp' WHEN (SELECT value FROM head)='dashboard' AND (SELECT i FROM head)=0 THEN 'build' WHEN (SELECT value FROM head) IS NULL OR ((SELECT value FROM head) IN ('--help','-h') ) THEN 'build' WHEN EXISTS (SELECT 1 FROM verbs WHERE name=(SELECT value FROM head)) THEN 'build' ELSE 'domain' END kind`;
const NATIVE = `WITH RECURSIVE a AS (SELECT key i,value FROM json_each(?1)), prefixes(i) AS (SELECT 0 UNION ALL SELECT prefixes.i+CASE WHEN a.value IN ('--language','--repo') THEN 2 ELSE 1 END FROM prefixes JOIN a ON a.i=prefixes.i WHERE a.value IN ('--language','--repo') OR a.value LIKE '--language=%' OR a.value LIKE '--repo=%'), head AS (SELECT i,value FROM a WHERE i=(SELECT MAX(i) FROM prefixes)) SELECT CASE WHEN (SELECT value FROM head) IN ('dashboard','mcp') THEN (SELECT value FROM head) WHEN json_extract(?1,'$[0]') IN ('--version','-V') THEN 'build' ELSE ?2 END kind, (SELECT i FROM head) position`;

/** 🧫️ The committed vectors. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Fixture;
}

/** 📜️ Whether the words, after the neutral options, start with a script file. */
function scriptArgument(document: Fixture, argv: readonly string[]): boolean {
  let index = 0;
  while (index < argv.length) {
    if (argv[index] === "--watch" || argv[index]!.startsWith("--cwd=")) index += 1;
    else if (argv[index] === "--cwd") index += 2;
    else break;
  }
  return index < argv.length && document.scriptExtensions.some((extension) => argv[index]!.endsWith(extension));
}

/** 🧭️ The route and arguments SQLite derives for one argument vector. */
function route(db: Database, document: Fixture, argv: readonly string[]): Plan {
  const json = JSON.stringify(argv);
  const selected = db.query(SELECTED).get(json) as { kind: string };
  const testAt = db.query(TEST_ROUTE).get(json) as { i: number } | null;
  const kind = testAt !== null ? "build" : argv[0] === "dev" || argv[0] === "mcp" || argv[0] === "dashboard" || !scriptArgument(document, argv) ? selected.kind : "script";
  const mcpAt = argv.indexOf("mcp"), boundary = argv.indexOf("--");
  const ordinary = selected.kind === "mcp" && kind === "mcp" ? argv.filter((_, index) => index !== mcpAt) : argv[0] === "dashboard" ? [...document.dashboardArguments, ...argv.slice(1)] : argv;
  const alias = testAt === null ? ordinary : [...argv.slice(0, testAt.i), "test-file", ...(argv.slice(testAt.i + 1, boundary < 0 ? undefined : boundary).includes("--affected") ? [] : ["--affected"]), ...argv.slice(testAt.i + 1)];
  const native = db.query(NATIVE).get(json, kind) as { kind: string; position: number | null };
  const nativeArguments = (native.kind === "dashboard" || native.kind === "mcp") && native.position !== null ? argv.filter((_, index) => index !== native.position) : alias;
  const at = native.position ?? 0, command = argv[at];
  const workspace = native.kind === "domain" && (db.query("SELECT EXISTS (SELECT 1 FROM json_each(?1) WHERE value=?2) hit").get(JSON.stringify(document.workspaceCommands), command ?? null) as { hit: number }).hit === 1;
  const script = native.kind === "domain" && scriptArgument(document, argv.slice(at));
  const journeys = command === "journeys";
  return { kind: journeys ? "build" : script ? "script" : workspace ? "workspace" : native.kind, arguments: journeys ? [...argv.slice(0, at), ...document.journeysArguments, ...argv.slice(at + 1)] : nativeArguments };
}

/** 🧭️ The route group a vector belongs to: the explicit OS MCP vectors, the script vectors, everything else. */
function group(vector: Vector): "os-mcp" | "script" | "tail" {
  return vector.argv[0] === "dev" ? "os-mcp" : (vector.native ?? vector).kind === "script" ? "script" : "tail";
}

/** 🗺️ The route and arguments SQLite derives for every vector of one group, keyed by vector id. */
function routed(ctx: AdapterContext, wanted: ReturnType<typeof group>) {
  const document = fixture(ctx), db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE verbs(name TEXT PRIMARY KEY)");
    for (const name of document.buildVerbs) db.query("INSERT INTO verbs VALUES (?)").run(name);
    const rows = document.vectors.filter((vector) => group(vector) === wanted);
    if (rows.length === 0) throw new Error(`${VECTORS} carries no ${wanted} vector`);
    return { projection: Object.fromEntries(rows.map((vector) => { const plan = route(db, document, vector.argv); return [vector.id, { kind: plan.kind, arguments: plan.arguments }]; })) };
  } finally {
    db.close();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "build-commands-preserve-argument-tail": { oracle: (ctx) => routed(ctx, "tail") },
    "os-mcp-route-keeps-its-arguments": { oracle: (ctx) => routed(ctx, "os-mcp") },
    "script-route-keeps-every-argument": { oracle: (ctx) => routed(ctx, "script") },
  },
});
