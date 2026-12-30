const {isDeepStrictEqual} = require("node:util");

/** 🧬️ ThinLTO imports copy a module's custom sections, so the linker may not import across modules when rustc does not own LTO. */
const finalOnlyOff = ["-C", "lto=off", "-C", "strip=symbols", "-C", "link-arg=--mllvm=-import-instr-limit=0"];

function verifyFinalOnlyLtoCapture(command, observedCommand, units) {
  const split = Array.isArray(command) ? command.indexOf("--") : -1;
  if (command?.[0] !== "rustc" || split < 1 ||
      !isDeepStrictEqual(command.slice(split + 1), finalOnlyOff) ||
      !isDeepStrictEqual(command, observedCommand) ||
      units?.length !== 1 || units[0].compilerProfile?.lto !== "thin" ||
      !isDeepStrictEqual(units[0].compilerFlags?.slice(-finalOnlyOff.length), finalOnlyOff)) {
    throw new Error("Cargo capture does not authenticate the requested final-only LTO override");
  }
}

function verifyDefaultFinalProfile(command) {
  const split = Array.isArray(command) ? command.indexOf("--") : -1;
  if (Array.isArray(command) && command[0] === "build" && split === -1) return;
  const tail = split < 1 ? [] : command.slice(split + 1);
  if (command?.[0] === "rustc" && tail.length === 2 && tail[0] === "-C" &&
      typeof tail[1] === "string" && tail[1].startsWith("link-arg=--Map=")) return;
  throw new Error("Cargo capture contains unexpected final Rust flags for the default profile");
}

module.exports = { finalOnlyOff, verifyDefaultFinalProfile, verifyFinalOnlyLtoCapture };
