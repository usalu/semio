import { dlopen, FFIType, ptr } from "bun:ffi";
if (process.platform !== "darwin") throw Error("macOS process census is required for this host");
const system = dlopen("/usr/lib/libSystem.B.dylib", {
  proc_listpids: { args: [FFIType.u32, FFIType.u32, FFIType.ptr, FFIType.i32], returns: FFIType.i32 },
  proc_pidinfo: { args: [FFIType.i32, FFIType.i32, FFIType.u64, FFIType.ptr, FFIType.i32], returns: FFIType.i32 },
  sysctl: { args: [FFIType.ptr, FFIType.u32, FFIType.ptr, FFIType.ptr, FFIType.ptr, FFIType.usize], returns: FFIType.i32 },
});
const ids = new Uint32Array(8192), bytes = system.symbols.proc_listpids(1, 0, ptr(ids), ids.byteLength);
if (bytes < 0 || bytes >= ids.byteLength) throw Error("process list was unavailable or truncated");
let inspected = 0, refused = 0;
for (const pid of ids.subarray(0, Math.floor(bytes / 4))) {
  if (!pid) continue;
  const mib = new Int32Array([1, 49, pid]), length = new BigUint64Array([262144n]), buffer = Buffer.alloc(262144);
  if (system.symbols.sysctl(ptr(mib), 3, ptr(buffer), ptr(length), null, 0) !== 0) { refused++; continue; }
  inspected++;
  const end = Number(length[0]), count = buffer.readInt32LE(0);
  let offset = buffer.indexOf(0, 4) + 1;
  while (offset > 0 && offset < end && buffer[offset] === 0) offset++;
  const args: string[] = [];
  for (let i = 0; i < count && offset > 0 && offset < end; i++) { const next = buffer.indexOf(0, offset); if (next < 0 || next >= end) break; args.push(buffer.toString("utf8", offset, next)); offset = next + 1; }
  const command = args.join(" ");
  if (/components.*describe.*stdio|follow-descriptor-capacity-retry|descriptors-capacity-retry/.test(command)) {
    const info = Buffer.alloc(256), size = system.symbols.proc_pidinfo(pid, 3, 0n, ptr(info), info.length);
    console.log(JSON.stringify({ pid, parentPid: size >= 20 ? info.readUInt32LE(16) : null, status: size >= 8 ? info.readUInt32LE(4) : null, command: command.replace(/(token|password|secret|key)=\S+/gi, "$1=[redacted]").slice(0, 3000) }));
  }
}
console.log(JSON.stringify({ inspected, refused, listed: bytes / 4 }));
system.close();
