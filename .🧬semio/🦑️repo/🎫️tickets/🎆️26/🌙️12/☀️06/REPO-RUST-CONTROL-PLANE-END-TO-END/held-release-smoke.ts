import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { constants, chmodSync, copyFileSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { createInterface } from "node:readline";
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1, decodeCargoProvenanceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { nativeRepoExecutableEvidenceV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import cargoSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json" with { type: "json" };

const root = resolve(import.meta.dir, "../../../../../../..");
const manifest = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml";
const digest = /^[0-9a-f]{64}$/u;

type Hold = {
    reason: "semio-cargo-held";
    version: 1;
    status: number;
    store: string;
    target: string | null;
    build: string | null;
    temporary: string | null;
    lane: string | null;
    capture: string | null;
};

/** 🧭️ Reads the exact held-record line and leaves ordinary Cargo output untouched. */
export function parseHold(line: string): Hold | undefined {
    if (!line.startsWith("{")) return;
    let value;
    try { value = JSON.parse(line); } catch { return; }
    if (value?.reason !== "semio-cargo-held") return;
    if (validateJsonSchemaSubset(cargoSchema.definitions.Hold, value).length) {
        throw Error("Invalid held Cargo record");
    }
    return value;
}

/** 📂️ Checks that a canonical file or directory stays physically under its declared owner. */
function descendant(owner: string, child: string): boolean {
    const tail = relative(owner, child);
    return tail !== "" && !isAbsolute(tail) && tail.split(sep)[0] !== "..";
}

/** 🔏️ Binds the exact executable to the held target and the attested compiler artifact. */
export function chooseCandidate(held: Hold, captureFile: string): { source: string; sha256: string } {
    if (held.status !== 0) {
        throw Error("Cargo release build exited with status " + held.status);
    }
    if (!held.target || !held.capture || !held.lane || resolve(root, held.capture) !== captureFile) {
        throw Error("Cargo release hold is missing its lane, target or requested capture");
    }
    const target = realpathSync(held.target);
    if (!descendant(realpathSync(held.store), target)) throw Error("Held target escapes its store");
    const capture = JSON.parse(readFileSync(captureFile, "utf8"));
    const receiptFile = captureFile + ".receipt.json";
    if (capture.schema !== "semio.cargo.capture/v1" || capture.version !== 1 || capture.exit?.status !== 0
        || typeof capture.receipt?.path !== "string" || resolve(root, capture.receipt.path) !== receiptFile
        || !digest.test(capture.receipt?.sha256 ?? "")
        || lstatSync(receiptFile).size > CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1) {
        throw Error("Matching successful Cargo receipt required");
    }
    const receiptBytes = readFileSync(receiptFile);
    if (createHash("sha256").update(receiptBytes).digest("hex") !== capture.receipt.sha256) {
        throw Error("Cargo receipt SHA-256 differs from its capture");
    }
    const receipt = decodeCargoProvenanceV1(receiptBytes.toString("utf8"));
    if (receipt.status !== 0 || receipt.cancelled || receipt.command !== "build") {
        throw Error("Receipt does not attest a successful Cargo build");
    }
    const units = receipt.units.filter(({ message }) => {
        const target = message.target;
        return message.reason === "compiler-artifact" && message.manifest_path === join(root, manifest)
            && typeof target === "object" && target !== null && "name" in target && target.name === "repo"
            && "kind" in target && Array.isArray(target.kind) && target.kind.includes("bin")
            && typeof message.executable === "string";
    });
    if (units.length !== 1) throw Error("Exactly one repo executable must be attested");
    const unit = units[0]!;
    const executable = unit.message.executable as string;
    const source = realpathSync(executable);
    const artifact = unit.artifacts.find((row) => row.path === executable);
    if (!descendant(target, source) || !artifact?.sha256 || !digest.test(artifact.sha256)) {
        throw Error("Compiler receipt does not attest a repo executable inside the held target");
    }
    return { source, sha256: artifact.sha256 };
}

/** 🧷️ Retains verified native bytes independently of the shortened Cargo lane lifetime. */
function retainCandidate(held: Hold, capture: string, directory: string): string {
    const { source, sha256 } = chooseCandidate(held, capture);
    const candidate = join(directory, process.platform === "win32" ? "repo.exe" : "repo");
    copyFileSync(source, candidate, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
    chmodSync(candidate, lstatSync(source).mode & 0o777);
    const saved = nativeRepoExecutableEvidenceV1(candidate, () => {}, process.platform);
    if (saved.digest !== sha256) throw Error("Retained executable differs from the compiler receipt");
    const help = execFileSync(candidate, ["--language=en", "--help"], { cwd: root, encoding: "utf8", timeout: 30_000 });
    if (!help.startsWith("repo - ")) throw Error("Retained binary failed its public help smoke");
    return JSON.stringify({ reason: "semio-repo-release-qualified", candidate, sha256, lane: held.lane, capture });
}

if (import.meta.main) {
    const args = process.argv.slice(2);
    if (args.length === 1 && args[0] === "--help") {
        console.log("Usage: repo tools exec --light bun -- <ticket>/held-release-smoke.ts");
    } else {
        if (args.length) throw Error("This smoke takes no arguments");
        const generated = join(import.meta.dir, "🗑️generated");
        mkdirSync(generated, { recursive: true });
        const directory = mkdtempSync(join(generated, "held-"));
        const capture = join(directory, "cargo.json");
        const child = spawn("repo", [
            "cargo", "--store=shared", "--configuration=release", "--hold", "--capture=" + capture,
            "--", "build", "-p", "semio-framework-repo-cli", "--bin", "repo",
        ], { cwd: root, stdio: ["pipe", "pipe", "inherit"] });
        const done = new Promise((complete) => {
            child.once("error", complete);
            child.once("close", complete);
        });
        const cancel = (signal: NodeJS.Signals) => child.kill(signal);
        const interrupt = () => cancel("SIGINT");
        const terminate = () => cancel("SIGTERM");
        process.once("SIGINT", interrupt);
        process.once("SIGTERM", terminate);
        const lines = createInterface({ input: child.stdout });
        let result: string | undefined;
        let failure: unknown;
        try {
            for await (const line of lines) {
                const held = parseHold(line);
                if (held) {
                    result = retainCandidate(held, capture, directory);
                    break;
                }
                console.log(line);
            }
        } catch (error) {
            failure = error;
        } finally {
            lines.close();
            child.stdout.resume();
            if (!child.stdin.destroyed) child.stdin.end();
        }
        const status = await done;
        process.removeListener("SIGINT", interrupt);
        process.removeListener("SIGTERM", terminate);
        if (status !== 0 || failure || !result) {
            rmSync(directory, { force: true, recursive: true });
            throw failure ?? Error(`Held release did not qualify (exit ${String(status)})`);
        }
        console.log(result);
    }
}
