import { strict as assert } from "node:assert";

type Artifact = { url: string; sha256: string };

export function artifactExpectations(serve: string, artifacts: Artifact[]): Artifact[] {
  const origin = new URL(serve).origin;
  assert.ok(Array.isArray(artifacts) && artifacts.length > 0, "Expected served artifact receipts");
  const result = artifacts.map(artifact => {
    const url = new URL(artifact.url, serve);
    assert.equal(url.origin, origin, "Artifact must belong to the served origin");
    assert.ok(!url.hash && /^[a-f0-9]{64}$/iu.test(artifact.sha256), "Invalid artifact identity");
    return { url: url.href, sha256: artifact.sha256.toLowerCase() };
  });
  assert.equal(new Set(result.map(item => item.url)).size, result.length, "Duplicate artifact URL");
  return result;
}

export function verifyArtifactObservations(expected: Artifact[], observed: Artifact[]) {
  for (const artifact of expected) {
    const hits = observed.filter(item => item.url === artifact.url);
    assert.ok(hits.length, `Browser did not load ${artifact.url}`);
    assert.ok(hits.every(hit => hit.sha256 === artifact.sha256), `Browser loaded unexpected bytes from ${artifact.url}`);
  }
}
