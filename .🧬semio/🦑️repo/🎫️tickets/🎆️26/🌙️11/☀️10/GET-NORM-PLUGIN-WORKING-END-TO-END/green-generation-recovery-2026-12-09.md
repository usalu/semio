# Green Generation Recovery (2026-12-09)

Both `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation` (TypeScript and schema) and `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` are absent. Read-only Git history contains no tracked prior implementation of `GREEN_GENERATION_POLICY_V1`.

The readiness caller needs platform triple, installed-release detection, receipt discovery and selection; MCP release and install additionally require verified adoption and publication. The readiness test provides a sample receipt but does not define receipt authentication, source and binary verification, freshness, selection semantics, installation atomicity or publishing authorization. The existing built-artifacts service verifies an exact source closure and toolchain identity, which is not the same contract as adopting an arbitrary newest green generation.

No replacement was created: inventing a receipt trust policy or returning an unconditional build fallback would respectively risk execution of unverified binaries or silently remove the requested adoption behavior. Recovery requires the fleet owner's source or an authoritative security and publication design. The parent's exact/original owner path may avoid this missing fleet path for the current release.
