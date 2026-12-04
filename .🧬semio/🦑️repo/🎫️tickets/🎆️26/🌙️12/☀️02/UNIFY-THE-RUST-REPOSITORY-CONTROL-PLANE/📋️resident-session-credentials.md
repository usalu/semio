# Resident session credentials

The Rust launcher resolves the current session from the shared agent-session registry. It verifies the exported address against the selected checkout, uses the session agent as the resident lane, and passes the address in the request environment. When there is no exported address, it derives the local identity from the supported client environment or process ancestry. The retained Go launcher uses the same exported address and the supported client environment for unexported identities. The resident service derives the executor address from the authenticated lane and replaces any address supplied by the caller.

An explicit `SEMIO_SERVICE_TOKEN` supersedes the session's private token file. Tokens stay in the authenticated protocol handshake. An ordinary local session can mint the existing short-lived capability. A closed or foreign session and a delegated session with a missing credential produce a terminal diagnostic before the handshake. Symlink credentials are refused and POSIX token files must be private. The resident service enforces signature, expiry, project, operation scope, and revocation without retrying as a local build when it refuses authorization.

## Shared fixtures

The language-neutral resident identity fixture covers issued and explicit precedence, a symlink with and without an explicit override, a publicly readable POSIX credential, the removal of a delegated token, a foreign worktree, a closed session and ordinary local minting. The Rust resident test filter passed all three tests. The retained Go launcher resident test filter passed using the same fixture.

## Live Bun service

[`verify-resident-identity.mjs`](verify-resident-identity.mjs) starts the actual Bun resident service in a ticket-local isolated checkout and exercises two freshly built command-line binaries. It uses the service to issue and revoke a genuine scoped credential. Both binaries ran the authorized target, refused a target outside the issued project, honored an explicitly supplied query-only token, refused the revoked credential, and refused after the token file was removed. The harness verifies the agent and address at the execution port, checks that the only accepted build is the authorized one, and checks for credential disclosure in process output and build environment. The process test ran on arm64 macOS. The full CLI also passed Windows GNU and Linux GNU cross-checks, and the retained Go launcher test binary cross-compiled for Windows AMD64.
