/** 🍎️ Replaces the consented macOS launcher with the native repository command in the same service process. */
const [binary, ...arguments_] = process.argv.slice(2);
if (!binary || !arguments_.length || typeof process.execve !== "function") {
  throw new Error("An exact native repository command and process replacement support are required");
}
process.execve(binary, [binary, ...arguments_], process.env);
