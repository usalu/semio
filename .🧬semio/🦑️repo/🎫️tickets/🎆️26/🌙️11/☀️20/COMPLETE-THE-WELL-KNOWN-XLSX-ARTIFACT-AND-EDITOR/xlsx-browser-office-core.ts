import {createHash} from "node:crypto";

/** 🧾 Verifies the core loaded by Chromium against the managed activation. */
export async function verifyOfficeCore(core: string | undefined, loaded: URL | undefined): Promise<string | undefined> {
  if (!core) return;
  if (!loaded) throw new Error("The browser did not load the expected Office component core");
  const response = await fetch(loaded, {redirect: "error"});
  if (!response.ok || !response.body) throw new Error(`Could not read the served Office core (${response.status})`);
  const hash = async (stream: ReadableStream<Uint8Array>) => {
    const digest = createHash("sha256");
    for await (const chunk of stream) digest.update(chunk);
    return digest.digest("hex");
  };
  const [expected, actual] = await Promise.all([hash(Bun.file(core).stream()), hash(response.body)]);
  if (actual !== expected) throw new Error(`The browser Office core has digest ${actual}; the managed instance has ${expected}`);
  return actual;
}
