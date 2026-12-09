/** 🚪️ Compilation entry: the actual router and its refusals against the JSON Schema of the authored arguments, evaluated by ajv.
 *
 * @see ./🥒️.feature
 * @see ../../📜️script.ts
 */
import Ajv from "ajv";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import { createPrintTemplateCompilationRouterV1, runPrintTemplateCompilationV1 } from "../../📜️script.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "./🧫️fixtures/🧬️schema/🔣️.json" with { type: "json" };

const SAMPLES: Record<string, readonly string[]> = { build: ["thesis"], complete: ["templates"], watch: [] };

/** 🧭️ A path with symbolic links resolved. */
function real(path: string): string {
  return realpathSync(path);
}

/** 📐️ The authored-arguments schema compiled by ajv in strict mode. */
function validator() {
  return new Ajv({ strict: true }).compile(schema);
}

/** 🎯️ The actual router created from the host's genuine invocation. */
function routerSubject(ctx: AdapterContext) {
  const router = createPrintTemplateCompilationRouterV1(ctx.invocation);
  let copied = false;
  try {
    createPrintTemplateCompilationRouterV1({ ...ctx.invocation });
  } catch {
    copied = true;
  }
  return { projection: { workspace: real(router.repoRoot), bundle: real(router.bundleRoot), routed: fixture.commands.map((command) => router.has(command)), copiedRefused: copied } };
}

/** 🔮️ The same facts from the caller workspace, the source checkout and the schema's own command branches. */
function routerOracle(ctx: AdapterContext) {
  const validate = validator();
  return { projection: { workspace: real(ctx.repoRoot), bundle: real(fileURLToPath(new URL("../../", import.meta.url))), routed: fixture.commands.map((command) => validate([command, ...(SAMPLES[command] ?? [])])), copiedRefused: true } };
}

/** 🎯️ What the actual entry does with each malformed command. */
async function refusalSubject(ctx: AdapterContext) {
  const verdicts: string[] = [];
  for (const row of fixture.refusals) {
    verdicts.push(await runPrintTemplateCompilationV1(row.arguments, ctx.invocation).then(() => "accepted", (error: unknown) => (String((error as Error).message).includes(row.error) ? "refused" : "refused-with-other-error")));
  }
  return { projection: { verdicts } };
}

/** 🔮️ What the argument schema says about the same commands. */
function refusalOracle() {
  const validate = validator();
  return { projection: { verdicts: fixture.refusals.map((row) => (validate(row.arguments) ? "accepted" : "refused")) } };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "entry-workspace-authority": { subject: routerSubject, oracle: routerOracle },
    "entry-refusals": { subject: refusalSubject, oracle: refusalOracle },
  },
});
