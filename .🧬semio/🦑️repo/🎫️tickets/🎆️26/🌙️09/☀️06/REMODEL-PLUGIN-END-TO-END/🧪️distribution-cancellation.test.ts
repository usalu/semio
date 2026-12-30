import { expect, test } from "bun:test";
import { EventEmitter, once } from "node:events";
import { readFileSync } from "node:fs";
import ts from "typescript";
import vectors from "./🧫️distribution-cancellation.json";

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
const tree = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const build = tree.statements.find((row) => ts.isClassDeclaration(row) && row.name?.text === "BuildScript");
if (!build || !ts.isClassDeclaration(build)) throw Error("BuildScript required");
const method = build.members.find((row) => ts.isMethodDeclaration(row) && row.name.getText(tree) === "buildDistributionV1");
if (!method) throw Error("Distribution build method required");
const js = ts.transpileModule("class BuildFixture {" + method.getText(tree) + "}\nreturn BuildFixture;",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

test("terminal and invocation cancellation interrupt the in-flight distribution compiler", async () => {
  for (const vector of vectors) {
    const parent = new AbortController();
    const process = Object.assign(new EventEmitter(), { exitCode: undefined as number | undefined });
    const compiler = new EventEmitter();
    let claimed: AbortSignal | undefined;
    let acknowledge!: () => void;
    const began = new Promise<void>((resolve) => { acknowledge = resolve; });
    const recheckSources = async () => {};
    const contribution = { browserEntry: "entry", releaseViteConfig: "config", ownerRoot: "/root" };
    const ports = {
      process,
      distributionContextV1: async () => ({ workspace: "/workspace", root: "/root", variant: "sample", renderer: "react", profile: "release" }),
      distributionSourceV1: () => ({ contribution, environment: {}, mode: "release", artifactInputs: [] }),
      scriptCompilerAdmissionControlV1: () => ({}),
      frameworkOsLockedPrefsEnv: () => ({}),
      resolveDevContributionFile: (_root: string, file: string) => file,
      linkDistributionEntry: async () => ({ modules: 1, problems: [], recheckSources }),
      buildViteArtifact: async (options: { signal: AbortSignal; recheckSources: () => Promise<void> }) => {
        expect(options.recheckSources).toBe(recheckSources);
        const { signal } = options;
        claimed = signal;
        const stopped = once(compiler, "exit", { signal });
        acknowledge();
        await stopped;
        return "/unexpected";
      },
    };
    const Fixture = new Function(...Object.keys(ports), js)(...Object.values(ports));
    const subject = Object.assign(new Fixture(), { invocation: { control: { signal: parent.signal } } });
    const running = subject.buildDistributionV1([]);
    const outcome = running.then((value: unknown) => ({ value }), (error: Error) => ({ error }));
    await began;
    if (vector.owner === "invocation") parent.abort();
    else process.emit(vector.owner === "terminal" ? "SIGINT" : "SIGTERM");
    const interrupted = claimed?.aborted;
    compiler.emit("exit");
    const result = await outcome;
    expect(interrupted).toBe(true);
    expect(process.exitCode ?? null).toBe(vector.expected);
    if (vector.expected === null) expect(result).toHaveProperty("error.code", "ABORT_ERR");
    else expect(result).toEqual({ value: undefined });
    expect(process.listenerCount("SIGINT") + process.listenerCount("SIGTERM")).toBe(0);
  }
});
