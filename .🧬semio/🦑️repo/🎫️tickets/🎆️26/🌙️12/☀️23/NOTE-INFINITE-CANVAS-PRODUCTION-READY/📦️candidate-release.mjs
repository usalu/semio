/** 🏷️ Verify the identity of a sealed Note release at an explicit loopback root. */
export async function requireCandidateRelease(rawUrl, artifact, readIdentity) {
  if (!rawUrl || typeof artifact !== "string" || !/^[a-f0-9]{64}$/u.test(artifact)) {
    throw Error("Set NOTE_CANDIDATE_ARTIFACT and SEMIO_PROBE_URL to the sealed local release.");
  }
  const url = new URL(rawUrl);
  if (url.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(url.hostname)
    || url.pathname !== "/" || url.username || url.password || url.search || url.hash) {
    throw Error("The candidate URL must point to a local release root.");
  }
  const identity = await readIdentity(url.href);
  if (identity?.profile !== "release" || identity.artifact !== artifact) {
    throw Error("The server is not serving the expected sealed release.");
  }
}
