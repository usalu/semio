import { runDeclaredRustBuildV1, runRepositoryCargoTests, runRepositoryPublishedCargoExecutableV1 } from "../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runInstalledScopeTests } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";

import {join} from "node:path";
import {readBuildMode} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";

const crates = ["semio-framework-repo-cli-event-stream", "semio-framework-repo-cli-command-framework", "semio-framework-repo-cli-mcp-verb", "semio-framework-repo-cli-tree-source-and-search", "semio-framework-repo-cli-verbs", "semio-framework-repo-cli", "semio-framework-repo-workspace"];

class BuildScript extends BundleScript {
  async run(segments:string[]):Promise<void>{await runDeclaredRustBuildV1(this.repoRoot,"@semio-tech/repo-cli-rs",this.root,this.invocation,segments);}
}

class BuildCliScript extends BundleScript {
  async run(segments:string[]):Promise<void>{await runDeclaredRustBuildV1(this.repoRoot,"@semio-tech/repo-cli-rs",this.root,this.invocation,segments,"build-cli");}
}

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runRepositoryCargoTests(crates, this.repoRoot, this.invocation, rest);
    await runInstalledScopeTests(this.repoRoot, this.invocation);
  }
}

/** ▶️ Runs the verified binary published by the build-cli target under the original invocation. */
class ExecScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const name = process.platform === "win32" ? "repo.exe" : "repo";
    const mode = readBuildMode(process.env.SEMIO_BUILD_MODE);
    const control = scriptCompilerAdmissionControlV1(this.invocation, "cargo:published-execution", 0);
    process.exitCode = await runRepositoryPublishedCargoExecutableV1(join(this.root, "Cargo.toml"), name, segments, this.repoRoot, mode, this.invocation, control);
  }
}

/** 🧭️ Builds the declared Rust frontend and runs the requested repository command. */
class RepoScript extends ExecScript {
  async run(segments: string[]): Promise<void> {
    await runDeclaredRustBuildV1(this.repoRoot, "@semio-tech/repo-cli-rs", this.root, this.invocation, [], "build-cli");
    await super.run(segments);
  }
}

/** 🔌️ Runs the MCP server through the same published frontend. */
class McpScript extends RepoScript {
  async run(segments: string[]): Promise<void> {
    await super.run(["mcp", ...segments]);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("build", BuildScript).register("build-cli", BuildCliScript).register("test", TestScript).register("mcp", McpScript).register("repo", RepoScript).register("exec", ExecScript);

await receiveOrOpenScriptProcessInvocationV1(process.env, "repo:cli", original => runScriptMain(router, { invocation: original }));
