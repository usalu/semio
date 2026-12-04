import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { resolve, join } from "node:path";
import { createHash } from "node:crypto";

const pid = Number(process.argv[2]);
if (!Number.isInteger(pid) || pid < 1) throw Error("Expected owning Cargo PID");
const root = resolve(import.meta.dir, "🗑️generated", "sqlite-repaired-capture");
mkdirSync(root, { recursive: true });
const source = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/🧪️tests/🔬️sqlite-storage-unit/🦀️.rs");
const sha = data => createHash("sha256").update(data).digest("hex");
const sourceHash = sha(readFileSync(source));
let cargoCreation, rustcIdentity, captured = false;
for (;;) {
  const cmd = "Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -eq " + pid + " -or $_.Name -eq 'rustc.exe' -or $_.Name -eq 'link.exe' } | Select-Object ProcessId,ParentProcessId,CreationDate,CommandLine | ConvertTo-Json -Compress";
  const scan = Bun.spawnSync(["powershell", "-NoProfile", "-Command", cmd], { stdout: "pipe", stderr: "pipe" });
  if (scan.exitCode !== 0) throw Error(scan.stderr.toString());
  const output = scan.stdout.toString().trim();
  const raw = output ? JSON.parse(output) : [];
  const entries = Array.isArray(raw) ? raw : [raw];
  const cargo = entries.find(x => x.ProcessId === pid);
  if (!cargo) { console.log(JSON.stringify({ event: "cargo-exited", captured })); break; }
  if (!cargoCreation) {
    if (!cargo.CommandLine?.includes("semio-os-kernel-db-storage-sqlite")) throw Error("Cargo PID does not own the expected package");
    cargoCreation = cargo.CreationDate;
  } else if (cargoCreation !== cargo.CreationDate) throw Error("Cargo PID was reused");
  const rustc = entries.find(x => x.ParentProcessId === pid && /rustc\.exe/i.test(x.CommandLine ?? ""));
  if (rustc) {
    const m = /@(?:"([^"]+)"|(\S+))/.exec(rustc.CommandLine ?? "");
    const argfile = m?.[1] ?? m?.[2];
    if (argfile && existsSync(argfile)) {
      const arg = readFileSync(argfile);
      const str = arg.toString("utf8");
      if (str.includes("--crate-name\ndb_storage_sqlite") && str.includes("--test")) {
        const identity = rustc.ProcessId + ":" + rustc.CreationDate;
        if (rustcIdentity && rustcIdentity !== identity) throw Error("Final rustc identity changed");
        rustcIdentity = identity;
        if (sha(readFileSync(source)) !== sourceHash) throw Error("Test source changed during capture");
        if (!existsSync(join(root, "rustc-args"))) {
          writeFileSync(join(root, "rustc-args"), arg);
          writeFileSync(join(root, "identity.json"), JSON.stringify({ cargo, rustc, argfile, rustcArgsSha256: sha(arg), source, sourceHash }, null, 2));
          console.log(JSON.stringify({ event: "rustc-captured", pid: rustc.ProcessId, sourceHash }));
        }
        const linker = entries.find(x => x.ParentProcessId === rustc.ProcessId && /link\.exe/i.test(x.CommandLine ?? ""));
        const lm = linker && /@(?:"([^"]+)"|(\S+))/.exec(linker.CommandLine ?? "");
        const responsePath = lm?.[1] ?? lm?.[2];
        if (responsePath && existsSync(responsePath)) {
          const rawResponse = readFileSync(responsePath);
          let args = rawResponse.toString("utf16le").replace(/^\uFEFF/, "").trim().split(/\r?\n/);
          const changes = [];
          let n = 0;
          args = args.map((line, index) => {
            if (/\.o(bj)?"?$/i.test(line)) {
              const original = line.slice(1, -1), copy = join(root, "o" + n++ + ".obj");
              const data = readFileSync(original);
              writeFileSync(copy, data);
              changes.push({ index, original, copy, sha256: sha(data) });
              return '"' + copy + '"';
            }
            if (/^"\/OUT:/i.test(line)) {
              changes.push({ index, original: line });
              return '"/OUT:' + join(root, "sqlite-test.exe") + '"';
            }
            return line;
          });
          if (n === 0 || changes.filter(x => !x.sha256).length !== 1) throw Error("Unexpected linker response");
          const originalCount = args.length;
          const added = ['"/PDB:' + join(root, "sqlite-test.pdb") + '"',
            '"/LIBPATH:C:/Program Files/Microsoft Visual Studio/18/Community/VC/Tools/MSVC/14.51.36231/lib/x64"',
            '"/LIBPATH:C:/Program Files (x86)/Windows Kits/10/Lib/10.0.26100.0/ucrt/x64"',
            '"/LIBPATH:C:/Program Files (x86)/Windows Kits/10/Lib/10.0.26100.0/um/x64"'];
          args.push(...added);
          const missing = args.filter(x => /^"[A-Za-z]:.*\.(rlib|obj|o)"$/i.test(x)).map(x => x.slice(1, -1)).filter(x => !existsSync(x));
          if (missing.length) throw Error("Missing inputs: " + JSON.stringify(missing));
          writeFileSync(join(root, "original-link.rsp"), rawResponse);
          writeFileSync(join(root, "link.rsp"), Buffer.concat([Buffer.from([255,254]), Buffer.from(args.join("\r\n") + "\r\n", "utf16le")]));
          writeFileSync(join(root, "manifest.json"), JSON.stringify({ cargo, rustc, linker, source, sourceHash, responsePath, sourceResponseSha256: sha(rawResponse), originalCount, changes, added, missing }, null, 2));
          console.log(JSON.stringify({ event: "link-captured", objects: n, originalCount, sourceHash, root }));
          captured = true;
          break;
        }
      }
    }
  }
  await Bun.sleep(500);
}
if (!captured) process.exitCode = 1;
