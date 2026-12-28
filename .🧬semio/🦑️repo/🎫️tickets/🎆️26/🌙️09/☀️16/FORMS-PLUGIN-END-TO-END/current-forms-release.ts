/** 🚦 Waits for current owner runs and advances the verified Forms Pages release in order. */
import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { setTimeout as delay } from "node:timers/promises";
import { formsFullBuildDigestV1, formsWorkspaceLockCommandV1, formsWorkspaceV1, fullBuildWitnessV1 } from "./forms-full-build-proof.ts";
import { playgroundReactOutputPath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts";
import { waitForGraphReceiptV1 } from "./graph-custody.ts";

const workspace = process.cwd();
const ticket = import.meta.dir;
const cancel = new AbortController();
process.once("SIGINT", () => cancel.abort());
process.once("SIGTERM", () => cancel.abort());

const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const catalog = resolve(workspace, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const launch = (script: string, ...args: string[]) => [join(ticket, "site-launch.ts"), workspace, script, ...args];

async function waitForOwners(label: string, runs: readonly string[]): Promise<void> {
  let nextReport = Date.now();
  while (true) {
    cancel.signal.throwIfAborted();
    const waiting: string[] = [];
    for (const id of runs) {
      const row = JSON.parse(await readFile(join(workspace, ".cache", "f", "runs", id, "run.json"), "utf8")) as {
        id: string;
        state: string;
        exitCode?: number;
      };
      if (row.id !== id) throw Error(`Unexpected repo run id for ${id}`);
      if (row.state === "running") waiting.push(id);
      else if (row.state !== "finished" || row.exitCode !== 0) throw Error(`${label}: repo run ${id} ended with ${row.state} (${row.exitCode ?? "unknown exit"})`);
    }
    if (waiting.length === 0) return;
    if (Date.now() >= nextReport) {
      console.log(`Waiting for ${label}: ${waiting.join(", ")}`);
      nextReport = Date.now() + 30_000;
    }
    await delay(5000, undefined, { signal: cancel.signal });
  }
}

async function waitForGraphOwner(name: string): Promise<string> {
  const file = join(ticket, "🗑️generated", name);
  let nextReport = Date.now();
  while (true) {
    cancel.signal.throwIfAborted();
    let content: string;
    try {
      content = await readFile(file, {encoding: "utf8", signal: cancel.signal});
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      if (Date.now() >= nextReport) {
        console.log("Waiting for verified NodeGraph build receipt");
        nextReport = Date.now() + 30_000;
      }
      await delay(5000, undefined, {signal: cancel.signal});
      continue;
    }
    const id = content.trim();
    if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id)) throw Error("Exact NodeGraph run id required");
    return id;
  }
}

async function step(label: string, args: string[], environment: NodeJS.ProcessEnv = {}): Promise<void> {
  cancel.signal.throwIfAborted();
  console.log(`Starting ${label}`);
  await new Promise<void>((complete, fail) => {
    const child = spawn("repo", args, { cwd: workspace, env: { ...process.env, SEMIO_LANGUAGE: "en", ...environment }, stdio: "inherit", signal: cancel.signal });
    child.once("error", fail);
    child.once("close", (code, signal) => code === 0 ? complete() : fail(Error(`${label} ended with ${code ?? signal}`)));
  });
}

/** 🧭️ Selects one scoped preview or full build and its owner receipts. */
export function parseFormsBuildOptionsV1(args: string[]) {
  const { values, positionals, tokens } = parseArgs({args, allowPositionals:true, tokens:true, options:{"omit-graph":{type:"boolean"},"poc-preview":{type:"boolean"},"build-only":{type:"boolean"},"lock-run":{type:"string"},"snapshot-root":{type:"string"}}});
  const names = tokens.filter(token => token.kind === "option").map(token => token.name);
  if (new Set(names).size !== names.length) throw Error("Duplicate Forms build option");
  const preview = values["poc-preview"] === true, snapshotRoot = values["snapshot-root"], lockOwner = values["lock-run"];
  if (!preview && values["build-only"] !== true) throw Error("Build with --build-only, then stage with --publish-after and both receipts.");
  if (preview !== (values["omit-graph"] === true) || preview === (values["build-only"] === true) || (snapshotRoot !== undefined && (!preview || !isAbsolute(snapshotRoot)))) throw Error("Snapshot root requires an absolute path and an editor-only preview");
  const [descriptor, transpiler, editor, graph] = positionals;
  const graphFile = graph?.match(/^@(graph-[A-Za-z0-9_-]{1,48}\.txt)$/u)?.[1];
  const owners = [descriptor, transpiler, editor, ...(preview || graphFile ? [] : [graph]), ...(lockOwner ? [lockOwner] : [])];
  if (positionals.length !== (preview ? 3 : 4) || new Set(owners).size !== owners.length || owners.some(id => !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id ?? ""))) throw Error("Exact Forms owner receipts required");
  return {descriptor:descriptor!,transpiler:transpiler!,editor:editor!,graph,graphFile,preview,snapshotRoot,lockOwner};
}

const args = process.argv.slice(2);
if (args[0] === "--publish-after") {
  const [, build, nativeFile] = args;
  if (args.length !== 3 || !build || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(build) || !nativeFile) {
    throw Error("Provide the completed Forms build run id and the native receipt file name.");
  }
  await waitForOwners("Forms static React build", [build]);
  const receipt = join(workspace, ".cache", "f", "runs", build);
  fullBuildWitnessV1(build, JSON.parse(await readFile(join(receipt, "run.json"), "utf8")), await readFile(join(receipt, "output.log"), "utf8"));
  await step("packed Forms Chromium acceptance and Pages staging", [join(ticket, "publish-forms.ts"), "--native-run-file", nativeFile, "--build-run", build]);
} else {
  const {descriptor, transpiler, editor, graph, graphFile, preview, snapshotRoot, lockOwner} = parseFormsBuildOptionsV1(args);

  await waitForOwners("native release tools and Forms workspace lock", [descriptor!, transpiler!, ...lockOwner ? [lockOwner] : []]);
  if (lockOwner) {
    const receipt = JSON.parse(await readFile(join(workspace, ".cache", "f", "runs", lockOwner, "run.json"), "utf8")) as {command?: string};
    const lock = await readFile(join(snapshotRoot ?? workspace, formsWorkspaceV1, "Cargo.lock"), "utf8");
    if (!formsWorkspaceLockCommandV1(receipt.command, workspace) ||
        !lock.includes('name = "semio-hub-forms"') || !lock.includes('name = "semio-hub-forms-component"')) {
      throw Error("The current Forms workspace lock receipt is required.");
    }
  }
  await step("Forms component and descriptor pair", ["./📜️script.ts", "dev", "browser-describe", "forms", ...(snapshotRoot ? ["--snapshot-root", snapshotRoot] : [])], { SEMIO_BUILD_MODE: "release" });
  if (preview) {
    await step("catalog generation", [join(ticket, "site-stage.ts"), "✏️s/🧑‍💻dev", "./🧩️catalog/📣️publication/📜️script.ts", "generate"], { SEMIO_BUILD_MODE: "release" });
    await step("Forms registry session", launch(`${os}/🔌️plugin/📇️registry/📜️script.ts`, "session", "forms"), { SITE_PLUGIN_CATALOG: catalog });
    const distribution = `${os}/🧑‍💻dev/🚚️distribution/📜️script.ts`;
    const environment = { SITE_PLUGIN_CATALOG: catalog, SEMIO_STATIC_SITE: "1", S_HUB_URL: "", S_DATA_DIR: "" };
    await waitForOwners("release editor engine", [editor!]);
    await step("Forms static React preview", launch(distribution, "build-preview", "forms", "react", "release"), environment);
  } else {
    const graphOwner = graphFile ? await waitForGraphOwner(graphFile) : graph!;
    await waitForOwners("release editor engine", [editor!]);
    await waitForGraphReceiptV1(workspace, graphOwner, cancel.signal);
    await step("Forms static React build", ["./📜️script.ts", "dev", "browser-build", "forms", "release"], {
      SEMIO_BUILD_MODE: "release", SEMIO_PLUGIN_CATALOG: undefined, SEMIO_STATIC_SITE: "1", S_HUB_URL: "", S_DATA_DIR: "", SEMIO_SITE_ENGINES: "editor,graph",
    });
    console.log("FORMS_FULL_BUILD_V1 " + await formsFullBuildDigestV1(playgroundReactOutputPath(workspace, workspace, { variant: "forms" }, "release"), cancel.signal));
  }
}
