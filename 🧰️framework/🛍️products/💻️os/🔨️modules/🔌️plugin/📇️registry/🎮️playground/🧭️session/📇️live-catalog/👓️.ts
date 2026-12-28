import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { readCutPlaygroundSessionV1, readPlaygroundSessionV1, readReceivedCutPlaygroundSessionV1 } from "../👓️reading/🟦️.ts";
import { scopedPluginRosterV1, type ScopedPluginRosterV1 } from "./🟦️.ts";

/** 🔒️ Reads an issued retained playground session before producing its scoped roster. */
export async function readScopedPluginRosterV1(...args: Parameters<typeof readPlaygroundSessionV1>): Promise<ScopedPluginRosterV1> {
  const retained = await readPlaygroundSessionV1(...args);
  const profile = readNativeCallerAuthorityV1(args[1].capabilities).original.buildMode;
  return scopedPluginRosterV1({ ...retained, profile });
}

/** 📸️ Projects a roster only from the same live parent-issued source cut. */
export async function readCutScopedPluginRosterV1(...args: Parameters<typeof readCutPlaygroundSessionV1>): Promise<ScopedPluginRosterV1> {
  const retained = await readCutPlaygroundSessionV1(...args);
  const profile = readNativeCallerAuthorityV1(args[0].capabilities).original.buildMode;
  return scopedPluginRosterV1({ ...retained, profile });
}

/** 🪪️ Projects the roster only while the issued consumer holds its received cut. */
export async function readReceivedCutScopedPluginRosterV1(...args: Parameters<typeof readReceivedCutPlaygroundSessionV1>): Promise<ScopedPluginRosterV1> {
  const retained = await readReceivedCutPlaygroundSessionV1(...args);
  const profile = readNativeCallerAuthorityV1(args[0].capabilities).original.buildMode;
  return scopedPluginRosterV1({ ...retained, profile });
}
