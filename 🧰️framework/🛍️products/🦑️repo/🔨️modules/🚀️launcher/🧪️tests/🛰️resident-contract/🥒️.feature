@capability-repo-launcher-resident-contract
@no-oracle-repo-launcher-resident-client
@comparison-ordered-json-v1
Feature: The resident service answers plain task commands before any runtime starts
  The launcher asks the resident service of its worktree before it provisions a runtime, streams
  the answer byte for byte and steps aside silently whenever no service can answer. Worktree ids
  and capability tokens are frozen in shared://🛰️resident-contract/🔣️.json and were computed
  independently with Python hashlib and hmac for the JavaScript service. Eligibility rows live in
  shared://🛰️resident-contract/eligibility.json, delegated identities in
  shared://🛰️resident-contract/identity.json and the private key matrix in
  shared://🛰️resident-contract/root-key.json and nowhere else

  @id-worktree-id-and-capability-vectors
  @level-fundamental
  @mode-conformance
  Scenario: The worktree id and the capability token equal the independently computed vectors
    Given the endpoint and capability vectors
    When the launcher names each worktree and mints each capability
    Then every id and every token equals the frozen value

  @id-endpoint-shapes
  @level-fundamental
  @mode-conformance
  Scenario: Endpoints stay below the sockaddr limit and are per user and worktree
    Given roots, runtime bases and user ids
    When the launcher computes the endpoint of each
    Then a long base falls back to the temporary directory and an empty base counts as unset
    And a Windows host gets a per-user pipe

  @id-eligibility-mode-and-agent-rows
  @level-fundamental
  @mode-conformance
  Scenario: Eligibility, mode and agent rules equal the JavaScript rules row by row
    Given the eligibility, mode and agent rows
    When the launcher decides each row
    Then every answer equals the stated one

  @id-served-request-streams-answer
  @level-quick
  @mode-conformance
  Scenario: A served request streams its answer
    Given a resident service for this worktree
    When the launcher runs a plain run command
    Then the service receives one hello and one request with the language preference, the bound environment and a launcher capability
    And its output arrives byte for byte and its exit code is the exit code of the launcher

  @id-agent-identity-and-issued-token
  @level-quick
  @mode-conformance
  Scenario: Delegated identity and credential selection follow the shared cases
    Given the delegated sessions and credentials of the identity fixture
    When the launcher runs a command under each of them
    Then the right credential is sent, a rejected one is refused without touching the transport and a revoked session is terminal

  @id-anything-else-steps-aside-silently
  @level-quick
  @mode-error
  Scenario: Anything else steps aside silently
    Given no service, an untrusted directory, no key, an ineligible command or the mode off
    When the launcher runs the command
    Then nothing is printed and the normal path runs

  @id-require-refuses-and-busy-exits-75
  @level-quick
  @mode-error
  Scenario: require and busy
    Given the mode require without a service or a busy service
    When the launcher runs the command
    Then it refuses in the chosen language, exit 1 for require and exit 75 for busy
    And a busy service is asked again six times with the shared waits, announced in both languages

  @id-busy-service-is-asked-again
  @level-quick
  @mode-conformance
  Scenario: A busy service is asked again until it answers
    Given a service that is busy twice and then answers
    When the launcher runs the command
    Then the answer of the third attempt is the exit code and a cancelled caller stops asking with exit 130

  @id-service-lost-after-acceptance
  @level-quick
  @mode-error
  Scenario: A service that disappears after accepting is reported and never rerun
    Given a service that closes the stream after a partial output
    When the launcher runs the command
    Then the exit code is 70 and the partial output stays

  @id-correlated-replies-only
  @level-quick
  @mode-error
  Scenario: Frames of another request cannot complete, print or restart the build
    Given a service that answers a foreign request id before its own
    When the launcher runs the command
    Then nothing foreign is printed and the lost stream ends with exit 70

  @id-only-build-routes-are-forwarded
  @level-quick
  @mode-conformance
  Scenario: Only build routes are forwarded
    Given a resident service for this worktree
    When the launcher runs a workspace, script or mcp route
    Then none of them is forwarded

  @id-real-service-answers
  @level-quick
  @mode-conformance
  Scenario: A running JavaScript service answers the client
    Given a service named by SEMIO_RESIDENT_SERVICE_ROOT and XDG_RUNTIME_DIR, or none
    When the launcher runs a build against it
    Then the client gets a real answer, or none is expected

  @id-runtime-directory-trust
  @level-quick
  @mode-conformance
  Scenario: The runtime directory is trusted only when it and its parent belong to the caller
    Given private, readable, writable, open, linked and missing directories
    When the launcher judges each one
    Then only a private leaf under a parent that nobody else can write is trusted

  @id-private-key-authority
  @level-quick
  @mode-conformance
  Scenario: The key reader matches the private authority matrix of Rust and Bun
    Given the key matrix of the key fixture
    When the launcher reads each key
    Then only a private regular key of 32 bytes in a private directory is accepted
