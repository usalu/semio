import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";

/** 🧾 Verifies the core loaded by Chromium against the managed activation. */
export async function verifyOfficeCore(core: string | undefined, loaded: (() => Promise<Uint8Array>) | undefined): Promise<string | undefined> {
  if (!core) return;
  if (!loaded) throw new Error("The browser did not load the expected Office component core");
  const expectedDigest = async () => {
    const digest = createHash("sha256");
    for await (const chunk of createReadStream(core)) digest.update(chunk);
    return digest.digest("hex");
  };
  const [expected, bytes] = await Promise.all([expectedDigest(), loaded()]);
  const actual = createHash("sha256").update(bytes).digest("hex");
  if (actual !== expected) throw new Error(`The browser Office core has digest ${actual}; the managed instance has ${expected}`);
  return actual;
}
