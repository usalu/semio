/** 🔎 Records the stack of a failure while preserving the original serialization operation. */
const original = globalThis.structuredClone;
globalThis.structuredClone = ((value: unknown, options?: StructuredSerializeOptions) => {
  try {
    return original(value, options);
  } catch (error) {
    if (error instanceof Error && error.name === "DataCloneError") {
      process.stderr.write((error.stack ?? error.name).split("\n").slice(0, 9).join("\n") + "\n");
    }
    throw error;
  }
}) as typeof structuredClone;
