/** 🏁️ Adapter of the workspace-entrypoint case: the declared developer client, the workspace script help and the schema of the frozen entrypoint vectors.
 *
 * @see ./🥒️.feature
 * @see ../../🧬️schema/🚪️entrypoint/🔣️.json
 */
import Ajv from "ajv";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { strict as assert } from "node:assert";
import client from "../../../💻️client/⌨️cli/📦️packages/🟦️typescript/📋️project.json" with { type: "json" };
import { rootCommandHelpV1, rootCommandRegistryV1 } from "../../../📚️library/🎛️commands/🗂️registry/🟦️.ts";
import native from "../../📦️packages/🦀️rust/📋️project.json" with { type: "json" };
import schema from "../../🧬️schema/🚪️entrypoint/🔣️.json" with { type: "json" };

const DECLARED = "shared://🏁️workspace-entrypoint/developer-client.json";
const INVOCATIONS = "shared://🚪️entrypoint/workspace-script-help.json";
const VECTORS = "shared://🚪️entrypoint/🔣️.json";

type Declared = { readonly build: string; readonly binary: string; readonly devAction: string };
type Invocation = { readonly argv: readonly string[]; readonly workspace: boolean; readonly windowsWorkspace?: boolean };
type Vector = { readonly id: string; readonly argv: readonly string[]; readonly workspaceHelp?: string };

/** 🧫️ A committed JSON document. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** 🧰️ The developer client against the declared build and the build intent of the native project. */
function developerClient(ctx: AdapterContext) {
  const expected = committed<Declared>(ctx, DECLARED), targets = client.targets as Record<string, { dependsOn?: readonly string[]; options?: { command: string; cwd: string } }>;
  const build = (native.targets["build-cli"] as { options: { cwd: string }; metadata: { semio: { rustBuildIntent: { binary: string } } } });
  assert.deepEqual(targets["build"]!.dependsOn, [expected.build]);
  assert.deepEqual(targets["dev"]!.dependsOn, ["build"]);
  assert.equal(targets["dev"]!.options!.command, expected.devAction);
  assert.equal(targets["dev"]!.options!.cwd, build.options.cwd);
  assert.equal(build.metadata.semio.rustBuildIntent.binary, expected.binary);
  return { projection: { buildDependsOn: targets["build"]!.dependsOn, devDependsOn: targets["dev"]!.dependsOn, devAction: targets["dev"]!.options!.command, binary: build.metadata.semio.rustBuildIntent.binary } };
}

/** 🆘️ The workspace invocations of the root script and the help the registry prints for them. */
function workspaceHelp(ctx: AdapterContext) {
  const verdicts = committed<readonly Invocation[]>(ctx, INVOCATIONS).map(({ argv, workspace, windowsWorkspace }) => {
    const [script = "", ...words] = argv;
    const expected = process.platform === "win32" ? windowsWorkspace ?? workspace : workspace;
    const local = process.platform === "win32" ? script.replaceAll("\\", "/") : script;
    assert.equal((local === "📜️script.ts" || local === "./📜️script.ts") && words.length > 0, expected, argv.join(" "));
    if (workspace) assert.ok(rootCommandHelpV1(rootCommandRegistryV1(), words, { SEMIO_LANGUAGE: "en" })?.includes("Usage:"), argv.join(" "));
    return { argv, workspace: expected };
  });
  const pages = committed<{ readonly vectors: readonly Vector[] }>(ctx, VECTORS).vectors.filter((vector) => vector.workspaceHelp !== undefined).map((vector) => {
    assert.equal(rootCommandHelpV1(rootCommandRegistryV1(), vector.argv, {}), vector.workspaceHelp, vector.id);
    return vector.id;
  });
  return { projection: { verdicts, pages } };
}

/** 📐️ The frozen vectors against their schema. */
function vectorsConform(ctx: AdapterContext) {
  const validate = new Ajv({ strict: false }).compile(schema);
  assert.equal(validate(committed(ctx, VECTORS)), true, JSON.stringify(validate.errors));
  return { projection: { violations: 0 } };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "developer-client-starts-declared-build": { subject: developerClient },
    "workspace-script-help-identifies-root-invocation": { subject: workspaceHelp },
    "entrypoint-vectors-conform-to-schema": { subject: vectorsConform },
  },
});
