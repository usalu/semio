import { VOLLEYBALL_SITE_HOST } from "../🌐️host.ts";

/** 🌐️ The public release origin used by the production browser journeys. */
export const PRODUCTION_ORIGIN = `https://${VOLLEYBALL_SITE_HOST}`;

/** ✅️ Rejects an unsuccessful response or a navigation away from the HTTPS production origin. */
export function assertProductionResponse(url: string, status: number | undefined): void {
  if (status !== 200 || new URL(url).origin !== PRODUCTION_ORIGIN) throw new Error(`Production response ${status ?? "missing"} at ${url}`);
}

/** 🎭️ Runs browser journeys against the public deployment without an artifact fallback. */
export async function productionVerification(env: Record<string, string | undefined>, run: () => Promise<void>): Promise<void> {
  const url = env.TEACHING_VOLLEYBALL_URL;
  const artifact = env.TEACHING_VOLLEYBALL_ARTIFACT;
  env.TEACHING_VOLLEYBALL_URL = PRODUCTION_ORIGIN;
  delete env.TEACHING_VOLLEYBALL_ARTIFACT;
  try {
    await run();
  } finally {
    if (url === undefined) delete env.TEACHING_VOLLEYBALL_URL;
    else env.TEACHING_VOLLEYBALL_URL = url;
    if (artifact === undefined) delete env.TEACHING_VOLLEYBALL_ARTIFACT;
    else env.TEACHING_VOLLEYBALL_ARTIFACT = artifact;
  }
}
