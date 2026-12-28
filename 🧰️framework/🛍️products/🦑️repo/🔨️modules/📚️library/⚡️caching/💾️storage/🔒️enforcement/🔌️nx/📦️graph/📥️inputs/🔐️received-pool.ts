import { lstatSync } from "node:fs";

/** 🛑️ A received graph cannot recreate a lost parent while its original reader may still hold it. */
export function requireReceivedNxPoolV1(directory: string, expectedRoot: string, receivedRoot: string | undefined): void {
  if (receivedRoot !== expectedRoot) throw new Error("Original received Nx graph pool binding required");
  const facts = lstatSync(directory, { throwIfNoEntry: false });
  if (!facts) throw new Error("Inherited Nx graph pool disappeared; retire the original invocation and its descendants, then retry through repo");
  if (!facts.isDirectory() || facts.isSymbolicLink()) throw new Error("Original received Nx graph pool directory required");
}
