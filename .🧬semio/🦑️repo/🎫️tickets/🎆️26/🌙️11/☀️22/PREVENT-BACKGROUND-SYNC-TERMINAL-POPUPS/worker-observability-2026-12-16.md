# Worker Observability Progress

## Command history

The shared mesh gate records start and finish timestamps, monotonic execution duration, exit code and transcript availability for successful, failed and refused invocations. It publishes the local transcript before indexing it. The transcript contains the request and the exact JSON line the gate prepares for stdout. Gate commands use JSON stdout for failures as well, so their recorded gate stderr is empty. The Windows window reads those records and shows duration, exit code and selectable output. The original command audit remains available as the history index.

The revised Windows notification-area application is installed. This machine is still running fleet gate version 11. The local gate source used to test changes is version 9. The newer installed gate was left in place, so newly captured transcripts were verified against the source integration test rather than through the live Windows listener. Earlier audit entries have no reconstructable transcript or missing timing fields to recover.

The remote-operation worker currently receives process streams at completion, constructs a structured result and returns bounded textual tails in its result envelope. The full command history still needs capture at process-stream ingress and authenticated retrieval. Stream ordering, byte offsets, retries, terminal observations, output retention and authorization are part of the shared handoff. No raw transcript is published to the fleet store by this change.

## Topology

The portable reader joins declared groups, service roles, ports and peer-group links with the mounted store's observed worker identities, platform, interfaces and prefixes, SSH ports and reachability causes, replica observations and build readiness. It preserves observation timestamps and presents unknown facts where the store omitted them. The Windows topology tab reads the same projection asynchronously and retains the previous observation on refresh failure.

The Windows app's topology reader successfully returned five declared groups and 21 observed workers from the G1 store. Its local worker had three recorded interfaces. These observations cover the mounted store. Cross-group reachability and complete fleet-wide execution history were outside this verification.

## Service ownership

The existing replica supervisor already manages role-specific children declared in the topology. The per-host graph service and Windows user-level mesh SSH task still have independent launch paths. This update leaves those service owners in place. Consolidation requires a coordinated cutover to one long-lived host with platform-managed startup, verified endpoint ownership, drain, rollback and account access on macOS, Linux and Windows.

## Verification

- The mesh transcript and topology contract tests passed under Bun with Ajv. The tests compare the serialized response, lifecycle correlation, refusal status, topology ordering, interface projection and missing-store behavior.
- The Windows installer compiled the status application and ran its shared fixture self-test. A background invocation of the same Windows topology reader returned the live observation above.
- The service cutover, live capture on the installed gate and macOS and Linux acceptance remain open. The copyable implementation and acceptance prompt is in [Fleet Worker Implementation Handoff](./cross-platform-worker-handoff.md).
