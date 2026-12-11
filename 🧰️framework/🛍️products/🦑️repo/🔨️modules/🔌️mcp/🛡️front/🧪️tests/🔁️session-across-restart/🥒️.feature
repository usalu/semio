@capability-mcp-front-session-survives-backend
@oracle-none-process-contract
Feature: One client session survives every backend life
  The front owns the client's stdio session. The backend is a replaceable child: it may boot slowly,
  crash mid-call, be replaced by a newer generation or refuse to start. The client sees one
  uninterrupted session: the handshake and the cached tool list are answered at once, requests that
  arrive while the backend is down wait with progress for a bounded time, a request lost with the
  backend gets a typed bilingual fault, and an unstartable backend ends in a typed bilingual fault
  while the front keeps retrying until the backend works again.

  @id-handshake-before-backend
  @level-fundamental
  Scenario: The handshake is answered before a slow backend is ready
    Given a backend that needs 1.5 seconds to boot
    When the client initializes and then calls a tool
    Then initialize is answered first, the call waits with progress and then succeeds

  @id-crash-mid-call
  @level-fundamental
  Scenario: A crash mid-call is typed and the next call waits for the new backend
    Given a backend that dies while running a call
    When the client calls a tool again
    Then the lost call fails with backend-lost in English and German and the next call is answered by a new backend

  @id-generation-change
  @level-fundamental
  Scenario: A changed generation restarts only an idle backend
    Given a watched generation record
    When the record changes while a call is running
    Then the running call finishes on the old backend and the next call runs on a new one

  @id-unstartable-backend
  @level-fundamental
  Scenario: An unstartable backend ends in a typed fault and recovers
    Given a backend that refuses to start
    When a call outlasts the wait bound
    Then it fails with backend-unavailable in English and German, and works again once the backend is repaired
