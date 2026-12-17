import {createHash} from "node:crypto";
import {chmodSync, closeSync, constants, fstatSync, lstatSync, mkdirSync, mkdtempSync, openSync, readSync, renameSync, writeFileSync} from "node:fs";
import {lstat, open, readdir, readlink, rm} from "node:fs/promises";
import {delimiter, dirname, join, relative, sep} from "node:path";
import {
  NATIVE_TOOLCHAINS_V1,
  CARGO_TOOL_IDS_V1,
  extractedLinkEscapesV1,
  nativeDistributionV1,
  nativeToolBinaryDirectoryV1,
  nativeToolDirectoryV1,
  nativeToolIdentityV1,
  nativeToolSpecV1,
  nativeToolPathV1,
  nativeToolUrlV1,
  pythonInterpreterBinaryV1,
  pythonInterpreterHomeV1,
  pythonInterpreterIdentityV1,
  pythonInterpreterUrlV1,
  pythonInterpreterV1,
  toolchainHostV1,
  toolchainMessageV1,
  type NativeDistributionV1,
  type NativeToolV1,
  type ToolchainHostV1,
} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";

/** 🔌️ Everything provisioning touches outside the file system: the network, child programs, the platform, the offline flag, the language environment and the log; replaceable so every host and every failure is testable on any host. */
export type NativeToolPortV1 = Readonly<{
  platform: NodeJS.Platform;
  offline: boolean;
  environment: Readonly<Record<string, string | undefined>>;
  fetch(url: string, signal: AbortSignal, pin?: Readonly<{sha256: string; bytes: number}>): Promise<Response>;
  run(command: string, args: readonly string[], cwd: string, signal: AbortSignal): Promise<void>;
  capture(command: string, args: readonly string[], cwd: string, signal: AbortSignal): Promise<string>;
  log(text: string): void;
  step?(name: "download" | "extract" | "verify" | "install", total?: number): void;
  progress?(received: number): void;
}>;
/** 🧾️ The receipt published next to an installed tool: who owns it, which pin it is and the digest of every executable. */
export type NativeToolReceiptV1 = Readonly<{owner: string; identity: string; files: Readonly<Record<string, string>>}>;

/** 🎯️ Everything one archive installation needs: what it is called, where it lives, where it comes from and which executable proves it. */
type ArchiveSubjectV1 = Readonly<{tool: string; version: string; host: ToolchainHostV1; directory: string; binaryDirectory: string; url: string; row: NativeDistributionV1; versionArguments: readonly string[]; identity: string}>;

const owner = "workspace:native-tools", ceiling = Object.freeze({entries: 200000, depth: 32});
const verificationChunkBytes = 64 * 1024;

function digest(path: string, signal?: AbortSignal): string {
  const block = Buffer.allocUnsafe(verificationChunkBytes), hash = createHash("sha256"), file = openSync(path, "r");
  try {
    for (;;) {
      signal?.throwIfAborted();
      const bytes = readSync(file, block, 0, block.length, null);
      if (bytes === 0) return hash.digest("hex");
      hash.update(block.subarray(0, bytes));
    }
  } finally { closeSync(file); }
}

async function digestAsync(path: string, signal: AbortSignal): Promise<string> {
  const block = Buffer.allocUnsafe(verificationChunkBytes), hash = createHash("sha256"), file = await open(path, "r");
  try {
    for (;;) {
      signal.throwIfAborted();
      const {bytesRead} = await file.read(block, 0, block.length, null);
      signal.throwIfAborted();
      if (bytesRead === 0) return hash.digest("hex");
      hash.update(block.subarray(0, bytesRead));
    }
  } finally { await file.close(); }
}

const regular = (path: string): boolean => {
  const stat = lstatSync(path);
  return stat.isFile() && !stat.isSymbolicLink();
};

/** 🛣️ Rejects a substituted directory between a path and the tools root; the root itself and its ancestors belong to the host, whose own links (`/var`, `/home`, and the tools mount a source snapshot links into its checkout) are legitimate. */
function plainDirectoryChain(path: string, root: string): void {
  for (let current = path; current.length >= root.length && (current === root || current.startsWith(root + sep)); current = dirname(current)) {
    if (current === root) return;
    try {
      const stat = lstatSync(current);
      if (!stat.isDirectory() || stat.isSymbolicLink()) throw new Error(toolchainMessageV1("directory", {path: current}));
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
  }
}

const toolSubject = (tool: NativeToolV1, host: ToolchainHostV1, toolsRoot: string): ArchiveSubjectV1 => ({tool, version: nativeToolSpecV1(tool).version, host, directory: nativeToolDirectoryV1(tool, host, toolsRoot), binaryDirectory: nativeToolBinaryDirectoryV1(tool, host, toolsRoot), url: nativeToolUrlV1(tool, host), row: nativeDistributionV1(tool, host), versionArguments: nativeToolSpecV1(tool).versionArguments, identity: nativeToolIdentityV1(tool, host)});
const interpreterSubject = (series: string, host: ToolchainHostV1, toolsRoot: string): ArchiveSubjectV1 => {
  const pin = pythonInterpreterV1(series, host);
  return {tool: "cpython", version: pin.version, host, directory: pythonInterpreterHomeV1(series, host, toolsRoot), binaryDirectory: dirname(pythonInterpreterBinaryV1(series, host, toolsRoot)), url: pythonInterpreterUrlV1(series, host), row: pin.distribution, versionArguments: pin.versionArguments, identity: pythonInterpreterIdentityV1(series, host)};
};

/** 🔐️ Checks the executables of one installed pin against its receipt and returns the directory that holds them. */
export function preparedNativeToolV1(tool: NativeToolV1, host: ToolchainHostV1, toolsRoot: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  return preparedArchiveV1(toolSubject(tool, host, toolsRoot), toolsRoot, environment);
}

function readToolReceiptText(path: string, signal?: AbortSignal): string | undefined {
  const maximum = NATIVE_TOOLCHAINS_V1.receiptMaximumBytes;
  const entry = lstatSync(path);
  if (!entry.isFile() || entry.size > maximum) return;
  const flags = process.platform === "win32" ? constants.O_RDONLY : constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0);
  const file = openSync(path, flags);
  try {
    const opened = fstatSync(file);
    if (!opened.isFile() || opened.dev !== entry.dev || opened.ino !== entry.ino || opened.size > maximum) return;
    const bytes = Buffer.allocUnsafe(opened.size);
    let offset = 0;
    while (offset < bytes.length) {
      signal?.throwIfAborted();
      const received = readSync(file, bytes, offset, bytes.length - offset, null);
      if (received === 0) break;
      offset += received;
    }
    signal?.throwIfAborted();
    if (offset === opened.size && fstatSync(file).size === opened.size) return bytes.toString("utf8");
  } finally { closeSync(file); }
}

function preparedArchiveV1(subject: ArchiveSubjectV1, toolsRoot: string, environment: Readonly<Record<string, string | undefined>>, signal?: AbortSignal): string {
  signal?.throwIfAborted();
  const {directory, row, version, host, tool} = subject;
  plainDirectoryChain(directory, toolsRoot);
  const invalidReceipt = () => new Error(toolchainMessageV1("receipt", {tool, version, path: ".toolchain.json"}, environment));
  let receipt: NativeToolReceiptV1 | undefined;
  try {
    const text = readToolReceiptText(join(directory, ".toolchain.json"), signal);
    if (text !== undefined) receipt = JSON.parse(text);
  } catch (error) {
    signal?.throwIfAborted();
    if ((error as NodeJS.ErrnoException).code === "ENOENT") throw new Error(toolchainMessageV1("missing", {tool, version}, environment));
    throw invalidReceipt();
  }
  const base = row.binaryDirectory === "." ? "" : row.binaryDirectory + "/";
  if (receipt?.owner !== owner || receipt.identity !== subject.identity || !receipt.files) throw invalidReceipt();
  for (const name of row.binaries) {
    const path = join(directory, ...(base + name).split("/")), recorded = receipt.files[base + name];
    if (recorded === undefined || !regular(path) || digest(path, signal) !== recorded) throw new Error(toolchainMessageV1("receipt", {tool, version, path: base + name}, environment));
  }
  return subject.binaryDirectory;
}

/** 🧪️ Walks an extracted tree under a finite ceiling and refuses a link that leaves it; every call is asynchronous, so a tree of hundreds of thousands of entries on a volume under an antivirus scan never holds the event loop of the process that serves the repository. */
export async function verifyExtractedTreeV1(root: string, signal: AbortSignal): Promise<number> {
  let count = 0;
  const visit = async (directory: string, depth: number): Promise<void> => {
    signal.throwIfAborted();
    if (depth > ceiling.depth) throw new Error(toolchainMessageV1("depth", {}));
    const entries = await readdir(directory, {withFileTypes: true});
    signal.throwIfAborted();
    for (const entry of entries) {
      signal.throwIfAborted();
      const path = join(directory, entry.name);
      if (++count > ceiling.entries) throw new Error(toolchainMessageV1("size", {}));
      const stat = await lstat(path);
      signal.throwIfAborted();
      if (stat.isSymbolicLink()) {
        const target = await readlink(path);
        signal.throwIfAborted();
        if (extractedLinkEscapesV1(relative(root, path), target)) throw new Error(toolchainMessageV1("link", {path: relative(root, path), target}));
      } else if (stat.isDirectory()) await visit(path, depth + 1);
      else if (!stat.isFile()) throw new Error(toolchainMessageV1("special", {path: relative(root, path)}));
    }
  };
  await visit(root, 0);
  signal.throwIfAborted();
  return count;
}

/** 📥️ Downloads one pinned archive into a private directory under its pinned size and SHA-256 and returns its path. */
async function download(subject: ArchiveSubjectV1, directory: string, port: NativeToolPortV1, signal: AbortSignal): Promise<string> {
  const {row, version, tool, host} = subject, values = {tool, version, host, bytes: row.bytes};
  if (port.offline) throw new Error(toolchainMessageV1("offline", values, port.environment));
  port.log(toolchainMessageV1("download", values, port.environment));
  port.step?.("download", row.bytes);
  const response = await port.fetch(subject.url, signal, {sha256: row.sha256, bytes: row.bytes});
  if (!response.ok || !response.body) throw new Error(toolchainMessageV1("http", {status: response.status, url: subject.url}, port.environment));
  const archive = join(directory, row.archive), file = await open(archive, "wx"), hash = createHash("sha256"), reader = response.body.getReader();
  let bytes = 0, reported = Date.now();
  try {
    for (let read = await reader.read(); !read.done; read = await reader.read()) {
      signal.throwIfAborted();
      bytes += read.value.byteLength;
      port.progress?.(bytes);
      if (Date.now() - reported >= 2000) {
        reported = Date.now();
        port.log(toolchainMessageV1("progress", {...values, received: bytes, percent: Math.floor(bytes * 100 / row.bytes)}, port.environment));
      }
      if (bytes > row.bytes) throw new Error(toolchainMessageV1("checksum", values, port.environment));
      hash.update(read.value);
      await file.writeFile(read.value);
    }
  } catch (error) {
    await reader.cancel().catch(() => undefined);
    throw error;
  } finally {
    await file.close();
  }
  if (bytes !== row.bytes || hash.digest("hex") !== row.sha256) throw new Error(toolchainMessageV1("checksum", values, port.environment));
  return archive;
}

/** 🗜️ Extracts a gzip tar inside the destination when `tar` cannot, keeping relative links that stay inside it. */
const linuxGzipExtractV1 = String.raw`
import gzip, os, sys, tarfile
archive, dest = sys.argv[1], os.path.realpath(sys.argv[2])
os.makedirs(dest, exist_ok=True)
def inside(path):
    path = os.path.normpath(path)
    if path != dest and not path.startswith(dest + os.sep):
        raise SystemExit(1)
    return path
with gzip.open(archive, "rb") as raw, tarfile.open(fileobj=raw, mode="r|") as tar:
    for member in tar:
        name = member.name.replace("\\", "/")
        parts = name.split("/")
        if parts[-1:] == [""]:
            parts = parts[:-1]
        if name.startswith("/") or not parts or any(part in ("", ".", "..") for part in parts):
            raise SystemExit(1)
        target = inside(os.path.join(dest, name))
        if member.isdir():
            os.makedirs(target, exist_ok=True)
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        if member.issym():
            link = member.linkname
            if link.startswith("/") or os.path.isabs(link):
                raise SystemExit(1)
            inside(os.path.join(os.path.dirname(target), link))
            if os.path.lexists(target):
                os.unlink(target)
            os.symlink(link, target)
            continue
        if not member.isreg():
            continue
        source = tar.extractfile(member)
        if source is None:
            continue
        with open(target, "wb") as output:
            output.write(source.read())
        os.chmod(target, member.mode & 0o777)
`;

/** 📦 Extracts a zip inside the destination when the system `unzip` cannot, rejecting paths that leave that destination. */
const linuxZipExtractV1 = String.raw`
import os, sys, zipfile
archive, dest = sys.argv[1], os.path.realpath(sys.argv[2])
os.makedirs(dest, exist_ok=True)
def inside(path):
    path = os.path.normpath(path)
    if path != dest and not path.startswith(dest + os.sep):
        raise SystemExit(1)
    return path
with zipfile.ZipFile(archive) as archive_file:
    for info in archive_file.infolist():
        name = info.filename.replace("\\", "/")
        parts = name.split("/")
        if parts[-1:] == [""]:
            parts = parts[:-1]
        if name.startswith("/") or not parts or any(part in ("", ".", "..") for part in parts):
            raise SystemExit(1)
        target = inside(os.path.join(dest, name))
        if name.endswith("/"):
            os.makedirs(target, exist_ok=True)
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with archive_file.open(info) as source, open(target, "wb") as output:
            output.write(source.read())
`;

/** 📦️ Provisions one pinned tool: download under the pinned checksum, unpack with the program every operating system ships, verify the tree, record the executables in a receipt and publish the directory by one rename; a second call finds the receipt and does nothing, and an installation without a receipt is not ours and is replaced. */
export async function prepareNativeToolV1(tool: NativeToolV1, host: ToolchainHostV1, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal): Promise<string> {
  return prepareArchiveV1(toolSubject(tool, host, toolsRoot), toolsRoot, port, signal);
}

async function prepareArchiveV1(subject: ArchiveSubjectV1, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal): Promise<string> {
  signal.throwIfAborted();
  const {directory, row, version, host, tool} = subject, parent = dirname(directory), values = {tool, version, host};
  plainDirectoryChain(parent, toolsRoot);
  try {
    lstatSync(directory);
    if (lstatSync(join(directory, ".toolchain.json"), {throwIfNoEntry: false}) !== undefined) return preparedArchiveV1(subject, toolsRoot, port.environment, signal);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
  mkdirSync(parent, {recursive: true});
  const temporary = mkdtempSync(join(parent, ".prepare-"));
  try {
    const archive = await download(subject, temporary, port, signal), extracted = join(temporary, "extracted");
    port.step?.("extract");
    mkdirSync(extracted);
    const extractors: Readonly<Record<string, Readonly<Record<string, readonly string[]>>>> = NATIVE_TOOLCHAINS_V1.extract;
    const [program, ...template] = extractors[row.format]![port.platform]!;
    const args = template.map(part => part.replace("{archive}", archive).replace("{destination}", extracted));
    try {
      await port.run(program!, args, temporary, signal);
    } catch (error) {
      signal.throwIfAborted();
      if (program === "unzip") await port.run("python3", ["-c", linuxZipExtractV1, archive, extracted], temporary, signal);
      else if (program === "tar" && args.includes("-xzf")) await port.run("python3", ["-c", linuxGzipExtractV1, archive, extracted], temporary, signal);
      else throw error;
    }
    const payload = row.prefix === "" ? extracted : join(extracted, row.prefix);
    if (!lstatSync(payload).isDirectory()) throw new Error(toolchainMessageV1("member", {...values, member: row.prefix}, port.environment));
    port.step?.("verify");
    await verifyExtractedTreeV1(payload, signal);
    const base = row.binaryDirectory === "." ? "" : row.binaryDirectory + "/", files: Record<string, string> = {};
    for (const name of row.binaries) {
      const path = join(payload, ...(base + name).split("/"));
      let present = true;
      try {
        present = regular(path);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
        present = false;
      }
      if (!present) throw new Error(toolchainMessageV1("binary", {...values, binary: name}, port.environment));
      if (port.platform !== "win32") chmodSync(path, 0o755);
      files[base + name] = await digestAsync(path, signal);
    }
    const main = join(payload, ...(base + row.binaries[0]!).split("/")), reported = await port.capture(main, [...subject.versionArguments], temporary, signal);
    if (!reported.includes(version)) throw new Error(toolchainMessageV1("pin", {tool, actual: reported.trim().split(/\r?\n/u)[0] ?? "", expected: version, source: subject.versionArguments.join(" ")}, port.environment));
    port.step?.("install");
    writeFileSync(join(payload, ".toolchain.json"), JSON.stringify({owner, identity: subject.identity, files}) + "\n");
    signal.throwIfAborted();
    try {
      if (lstatSync(directory, {throwIfNoEntry: false}) !== undefined && lstatSync(join(directory, ".toolchain.json"), {throwIfNoEntry: false}) === undefined) renameSync(directory, join(temporary, "unreceipted"));
      renameSync(payload, directory);
    } catch (error) {
      if (!["EEXIST", "ENOTEMPTY", "EPERM", "EACCES"].includes((error as NodeJS.ErrnoException).code ?? "")) throw error;
      try {
        lstatSync(directory);
      } catch {
        throw error;
      }
    }
    return preparedArchiveV1(subject, toolsRoot, port.environment, signal);
  } finally {
    await rm(temporary, {recursive: true, force: true, maxRetries: 3, retryDelay: 200});
  }
}

/** 🐍️ Provisions one pinned CPython of the running host the way a tool is provisioned (fleet tier first, checksum-gated, receipt, one rename) into the directory uv recognises as a managed installation, and returns its executable. */
export async function prepareInterpreterV1(series: string, host: ToolchainHostV1, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal): Promise<string> {
  const subject = interpreterSubject(series, host, toolsRoot);
  await prepareArchiveV1(subject, toolsRoot, port, signal);
  return pythonInterpreterBinaryV1(series, host, toolsRoot);
}

/** 🐍️ Provisions the pinned CPython of every named series in order (or only finds them) and returns the executable of each; a cancelled signal stops between and inside downloads. */
export async function provisionInterpretersV1(series: readonly string[], toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean = true, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string>>> {
  const binaries: Record<string, string> = {};
  for (const name of series) {
    signal.throwIfAborted();
    binaries[name] = provision ? await prepareInterpreterV1(name, host, toolsRoot, port, signal) : (preparedArchiveV1(interpreterSubject(name, host, toolsRoot), toolsRoot, port.environment, signal), pythonInterpreterBinaryV1(name, host, toolsRoot));
  }
  return Object.freeze(binaries);
}

/** 🧭️ Puts the pinned tools first on the `PATH` of an environment, under the spelling of the variable that environment already uses. */
export function withPinnedNativePathV1(environment: Readonly<Record<string, string | undefined>>, host: ToolchainHostV1, toolsRoot: string, tools: readonly NativeToolV1[] = ["cmake", "ninja"]): Readonly<Record<string, string | undefined>> {
  const key = Object.keys(environment).find(name => name.toLowerCase() === "path") ?? "PATH";
  return Object.freeze({...environment, [key]: [...nativeToolPathV1(host, toolsRoot, tools), ...(environment[key] ?? "").split(delimiter).filter(Boolean)].join(delimiter)});
}

/** 🏁️ Provisions the named pinned tools of the running host (or finds them) in order and returns the directory of each; a cancelled signal stops between and inside downloads. */
export async function provisionNativeToolsV1(tools: readonly NativeToolV1[], toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean = true, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string>>> {
  const directories: Record<string, string> = {};
  for (const tool of tools) {
    signal.throwIfAborted();
    directories[tool] = provision ? await prepareNativeToolV1(tool, host, toolsRoot, port, signal) : preparedArchiveV1(toolSubject(tool, host, toolsRoot), toolsRoot, port.environment, signal);
  }
  return Object.freeze(directories);
}

/** 🧲️ Provisions the pinned CMake and Ninja of the running host (or finds them) and returns the environment that selects them. */
export async function pinnedNativeEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string | undefined>>> {
  await provisionNativeToolsV1(["cmake", "ninja"], toolsRoot, port, signal, provision, host);
  return withPinnedNativePathV1(environment, host, toolsRoot);
}

/** 🐍️ Provisions the pinned uv of the running host (or finds it) and returns the environment every uv command of the repository runs under: the pinned `bin` first on `PATH`, so no uv found on the machine is ever used. */
export async function pinnedUvEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean = true, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string | undefined>>> {
  await provisionNativeToolsV1(["uv"], toolsRoot, port, signal, provision, host);
  return withPinnedNativePathV1(environment, host, toolsRoot, ["uv"]);
}

/** 🐹️ Provisions the pinned Go of the running host (or finds it) and returns the environment every Go command of the repository runs under: the pinned `bin` first on `PATH`, `GOROOT` the pinned directory and the local toolchain only, so nothing depends on a Go found on the machine. */
export async function pinnedGoEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean = true, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string | undefined>>> {
  await provisionNativeToolsV1(["go"], toolsRoot, port, signal, provision, host);
  return Object.freeze({...withPinnedNativePathV1(environment, host, toolsRoot, ["go"]), ...NATIVE_TOOLCHAINS_V1.go.variables, GOROOT: nativeToolDirectoryV1("go", host, toolsRoot)});
}

/** 🦀️ Provisions receipt-verified Cargo test tools inside the caller-owned root while retaining its Cargo home and compiler environment. */
export async function pinnedCargoToolsEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, toolsRoot: string, port: NativeToolPortV1, signal: AbortSignal, provision: boolean = true, host: ToolchainHostV1 = toolchainHostV1()): Promise<Readonly<Record<string, string | undefined>>> {
  const tools = CARGO_TOOL_IDS_V1;
  const directories = await provisionNativeToolsV1(tools, toolsRoot, port, signal, provision, host);
  return Object.freeze({...withPinnedNativePathV1(environment, host, toolsRoot, tools), ...Object.fromEntries(tools.map(tool => ["SEMIO_TOOL_" + tool.toUpperCase().replaceAll("-", "_"), join(directories[tool]!, nativeDistributionV1(tool, host).binaries[0]!)]))});
}
