import { spawn } from "node:child_process";

const [binary, test, bytes] = process.argv.slice(2);
if (!binary || !test || !/^[1-9][0-9]*$/.test(bytes ?? "")) {
  throw Error("Usage: trace-norm-close-release.ts <test-binary> <test-filter> <release-bytes>");
}
const register = process.arch === "arm64" ? "$x1" : "$rsi";
const debuggerPath = process.env.NORM_DEBUGGER ?? "lldb";
const child = spawn(debuggerPath, [
  "--batch",
  "-o", "settings set target.disable-aslr false",
  "-o", `breakpoint set --func-regex ___rust_dealloc$ --condition "${register} == ${bytes}"`,
  "-o", 'breakpoint command add -o "bt 18" -o "continue" 1',
  "-o", "run",
  "--", binary, test,
], { stdio: "inherit", windowsHide: true });
process.exitCode = await new Promise<number>((resolve, reject) => {
  child.once("error", reject);
  child.once("close", status => resolve(status ?? 1));
});
