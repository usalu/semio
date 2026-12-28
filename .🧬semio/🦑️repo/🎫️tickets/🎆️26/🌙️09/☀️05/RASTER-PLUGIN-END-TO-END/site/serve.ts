import { resolve } from "node:path";
import { holdStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

/** 🌐️ Serves a ticket preview with the release host until cancelled. */
export async function runPreview(folder: string, port: number, signal: AbortSignal, ready: (origin: string) => void): Promise<void> {
  if (!Number.isInteger(port) || port < 0 || port > 65535) throw new Error("Port must be an integer from 0 to 65535");
  await holdStaticSite(resolve(folder), port, signal, ready);
}

if (import.meta.main) {
  const [folder = ".", port = "8799", ...rest] = process.argv.slice(2);
  if (rest.length || !/^\d+$/u.test(port)) throw new Error("Provide a site folder and optional port");
  const controller = new AbortController();
  const stop = () => controller.abort();
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    await runPreview(folder, Number(port), controller.signal, origin => console.log("serving " + resolve(folder) + " on " + origin + "/"));
  } finally {
    process.removeListener("SIGINT", stop);
    process.removeListener("SIGTERM", stop);
  }
}
