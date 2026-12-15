import { closeSync, fsyncSync, lstatSync, openSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

class CargoFailureCustodyV1 {
  private readonly owner: string;
  constructor(owner: string = "") {this.owner=owner;}
  private records: CargoDiagnosticRecordV1[] = [];
  private bytes = 0;
  private dropped = 0;
  private malformed = 0;
  private stderr: string[] = [];
  private stderrBytes = 0;
  private droppedStderr = 0;
  private clippedStderr = 0;
  private capturingStderr = false;
  /** 🧯️ Captures Cargo and linker error blocks that do not arrive as compiler-message JSON. */
  observeStderr(line: string): void {
    const plain = line.replace(/\x1b\[[0-9;]*m/gu, "");
    if (/^(?:error(?:\[[A-Z0-9]+\])?:|fatal error:|Caused by:)/u.test(plain)) this.capturingStderr = true;
    else if (/^(?:warning(?:\[[A-Z0-9]+\])?:|\s*(?:Compiling|Checking|Finished) )/u.test(plain)) this.capturingStderr = false;
    if (!this.capturingStderr) return;
    const text = line.slice(0, 4096);
    if (text.length !== line.length) this.clippedStderr++;
    const size = Buffer.byteLength(JSON.stringify(text));
    if (this.stderr.length >= 128 || size > 32768 - this.stderrBytes) {
      this.droppedStderr++;
      return;
    }
    this.stderr.push(text);
    this.stderrBytes += size;
  }
  observe(value: unknown): void {
    if (!value || typeof value !== "object") return;
    const row = value as { reason?: unknown; package_id?: unknown; message?: { level?: unknown; message?: unknown; rendered?: unknown } };
    if (row.reason !== "compiler-message" || row.message?.level !== "error") return;
    const p = typeof row.package_id === "string" ? row.package_id : "",
      m = typeof row.message.message === "string" ? row.message.message : "",
      r = typeof row.message.rendered === "string" ? row.message.rendered : "";
    const record = { package: p.slice(0, 512), message: m.slice(0, 4096), rendered: r.slice(0, 8192), clipped: p.length > 512 || m.length > 4096 || r.length > 8192 };
    const size = Buffer.byteLength(JSON.stringify(record));
    if (this.records.length >= 32 || size > 90112 - this.bytes) {
      this.dropped++;
      return;
    }
    this.records.push(record);
    this.bytes += size;
  }
  invalid(): void {
    this.malformed++;
  }
  finish(environment: Readonly<Record<string, string | undefined>>, exitCode: number | null, signal: string | null, runDirectory: (id: string) => string): { path: string; sha256: string; bytes: number } | undefined {
    if (exitCode === 0 && signal === null) return undefined;
    const directory = environment.SEMIO_RUN_DIRECTORY,
      id = environment.SEMIO_RUN_ID;
    if (!directory || !id || !isAbsolute(directory)) throw Error("managed run directory required");
    const expected = runDirectory(id);
    if (!isAbsolute(expected) || resolve(directory) !== resolve(expected)) throw Error("canonical managed run directory required");
    if (!lstatSync(directory).isDirectory() || lstatSync(directory).isSymbolicLink()) throw Error("physical managed run directory required");
    const physicalParent = realpathSync(dirname(expected)),
      physicalRun = realpathSync(directory),
      distance = relative(physicalParent, physicalRun);
    if (isAbsolute(distance) || distance !== id) throw Error("contained managed run directory required");
    const run = JSON.parse(readFileSync(join(directory, "run.json"), "utf8"));
    if (run.version !== 1 || run.id !== id || run.state !== "running") throw Error("running managed run record required");
    const record: CargoFailureRecordV1 = {
      version: 1,
      run: id,
      owner: this.owner.slice(0, 512),
      exitCode,
      signal,
      records: this.records,
      dropped: this.dropped,
      malformed: this.malformed,
      stderr: this.stderr,
      droppedStderr: this.droppedStderr,
      clippedStderr: this.clippedStderr,
    };
    const data = Buffer.from(JSON.stringify(record) + "\n");
    let path = "",
      fd: number | undefined;
    for (let i = 0; i < 32; i++) {
      path = join(directory, `cargo-failure-${i}.json`);
      try {
        fd = openSync(path, "wx", 0o600);
        break;
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      }
    }
    if (fd === undefined) {
      const overflow = join(directory, "cargo-failure-overflow");
      try {
        writeFileSync(overflow, "capacity exceeded\n", { flag: "wx", mode: 0o600 });
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      }
      throw Error("managed run Cargo failure capacity exceeded");
    }
    try {
      writeFileSync(fd, data);
      fsyncSync(fd);
    } finally {
      closeSync(fd);
    }
    const sha256 = createHash("sha256").update(data).digest("hex");
    return { path, sha256, bytes: data.length };
  }
}

type CargoDiagnosticRecordV1 = Readonly<{ package: string; message: string; rendered: string; clipped: boolean }>;
type CargoFailureRecordV1 = Readonly<{
  version: 1;
  run: string;
  owner: string;
  exitCode: number | null;
  signal: string | null;
  records: readonly CargoDiagnosticRecordV1[];
  dropped: number;
  malformed: number;
  stderr: readonly string[];
  droppedStderr: number;
  clippedStderr: number;
}>;
type CargoFailureReceiptV1 = Readonly<{ path: string; sha256: string; bytes: number }>;
type CargoDrainResultV1 = Readonly<{ kind: "success" }> | Readonly<{ kind: "saved"; receipt: CargoFailureReceiptV1 }> | Readonly<{ kind: "refused"; reason: string }>;

/** 🔀️ Routes Cargo output and finalizes bounded failure evidence after the child closes. */
export class CargoDiagnosticDrainV1 {
  private readonly custody: CargoFailureCustodyV1;
  private readonly onCompilerMessage: (value: unknown) => void;
  private readonly onStderr: (line: string) => void;
  private readonly runDirectory: (id: string) => string;
  private readonly persist?: (write: () => CargoFailureReceiptV1 | undefined) => CargoFailureReceiptV1 | undefined;
  constructor(
    owner: string,
    onCompilerMessage: (value: unknown) => void,
    onStderr: (line: string) => void,
    runDirectory: (id: string) => string,
    persist?: (write: () => CargoFailureReceiptV1 | undefined) => CargoFailureReceiptV1 | undefined,
  ) {
    this.onCompilerMessage = onCompilerMessage;
    this.onStderr = onStderr;
    this.runDirectory = runDirectory;
    this.persist = persist;
    this.custody = new CargoFailureCustodyV1(owner);
  }
  stdout(line: string): { parsed: true; value: any } | { parsed: false } {
    let value: unknown;
    try {
      value = JSON.parse(line);
    } catch {
      this.custody.invalid();
      return { parsed: false };
    }
    this.custody.observe(value);
    this.onCompilerMessage(value);
    return { parsed: true, value };
  }
  stderr(line: string): void {
    this.custody.observeStderr(line);
    this.onStderr(line);
  }
  finish(environment: Readonly<Record<string, string | undefined>>, code: number | null, signal: string | null): CargoDrainResultV1 {
    try {
      const write = () => this.custody.finish(environment, code, signal, this.runDirectory);
      const receipt = this.persist ? this.persist(write) : write();
      return receipt ? { kind: "saved", receipt } : { kind: "success" };
    } catch (error) {
      return { kind: "refused", reason: String(error) };
    }
  }
}
