const {isDeepStrictEqual} = require("node:util");
const owner = "semio-s-artifact-stdio-pdf-snapshot-2";
const setting = 'profile.dev.package."' + owner + '".opt-level=1';
function snapshotOptArgument(value) {
  if (value === undefined) return [];
  if (value !== "1") throw Error("Unsupported snapshot optimization selector");
  return ["--config", setting];
}
function verifySnapshotOpt(capture, receipt, value) {
  snapshotOptArgument(value);
  if (value === undefined) return;
  const command = capture.command;
  if (!Array.isArray(command) || !isDeepStrictEqual(command, receipt.args)) throw Error("Snapshot optimization command receipt mismatch");
  const prefix = 'profile.dev.package."' + owner + '".opt-level=';
  const matches = command.flatMap((arg, index) => arg === "--config" && typeof command[index + 1] === "string" && command[index + 1].startsWith(prefix) ? [command[index + 1]] : []);
  if (matches.length !== 1 || matches[0] !== setting) throw Error("Snapshot optimization selector mismatch");
  const units = capture.graph?.units?.filter(unit => unit.packageName === owner && unit.platform === "wasm32-wasip2" && unit.kind === "library" && unit.operation === "build");
  const profile = units?.length === 1 ? units[0].compilerProfile : null;
  if (!profile || profile.name !== "dev" || profile.opt_level !== "1" || profile.codegen_units !== 32 || profile.lto !== "thin" || profile.debug_assertions !== true || profile.overflow_checks !== true) throw Error("Snapshot optimization graph mismatch");
}
module.exports = { snapshotOptArgument, verifySnapshotOpt };
