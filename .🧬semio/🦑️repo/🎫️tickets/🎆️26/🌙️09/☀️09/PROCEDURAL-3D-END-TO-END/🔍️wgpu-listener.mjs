/** 🔌️ Reads the complete local listener owner set through the host adapter. */
import { spawnSync } from "node:child_process";
export function listenerPids(port) {
  const command = process.platform === "win32" ? "powershell.exe" : "lsof";
  const args = process.platform === "win32" ? ["-NoProfile", "-NonInteractive", "-Command", `Get-NetTCPConnection -State Listen -LocalPort ${port} -ErrorAction Stop | Select-Object -ExpandProperty OwningProcess -Unique`] : ["-nP", `-iTCP:${port}`, "-sTCP:LISTEN", "-Fp"];
  const result = spawnSync(command, args, { encoding: "utf8", timeout: 5000, windowsHide: true });
  if (result.status !== 0 || result.error) throw Error("Listener ownership unavailable");
  const lines = result.stdout.trim().split(/\r?\n/);
  if (!lines.length || lines.some(line => !(process.platform === "win32" ? /^\d+$/ : /^[pf]\d+$/).test(line)) || (process.platform !== "win32" && !lines[0].startsWith("p"))) throw Error("Ambiguous listener ownership");
  return [...new Set(lines.filter(line => process.platform === "win32" || line.startsWith("p")).map(line => Number(process.platform === "win32" ? line : line.slice(1))))];
}
