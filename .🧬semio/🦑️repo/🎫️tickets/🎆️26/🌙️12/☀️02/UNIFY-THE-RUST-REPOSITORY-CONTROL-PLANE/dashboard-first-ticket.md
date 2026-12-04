# Opening a First Ticket from the Dashboard

## Human Workflow

The standalone dashboard previously offered local draft creation and actions on existing tickets. The red journey loaded two views with an empty ticket collection and failed to find a way to open the first repository ticket.

**New Task → Tickets → Open Ticket** opens a typed English or German form for a title, goal ID, work request, and client. Goal and client have no default. Goal IDs are available through the dashboard goal list. The action assigns 🎫️ and starts after the developer confirms the repository change. It creates a local repository ticket through the Rust ticket lifecycle, which attaches the canonical first interaction and emits `ticket.open.ended`. The operation uses the repository Git author and checkpoint, the host system, and the explicitly selected client. Its supervised task reports the resulting ID. The next launcher open discovers the new ticket and its repository actions. This action uses Rust even when the dashboard was configured to use Go for other domain operations.

The Rust lifecycle, Go lifecycle, and direct Go ticket creator claim a new dated ticket directory exclusively on the same physical checkout. Only the successful owner can write the important document and ticket data. A simultaneous claimant gets the existing title conflict and never writes an interaction or event for that attempt. The dashboard action also disables remote issue management and leaves durable work in the local repository when the coordinator is unavailable.

## Verification

The retained macOS ARM64 journey used `portable-pty` and `vt100` to drive two independent dashboard views over the same empty ticket collection and supervisor. One view used English with the Rust preference and selected Codex. The other used German with the Go preference and selected Claude Code. They supplied different requests for the same title and both confirmed. The daemon saw two distinct supervised sessions. It produced one success and one conflict. The only persisted document contained exactly the winning prompt, client, goal, icon, system, and first interaction. A private loopback HTTP endpoint received one canonical `ticket.open.ended` envelope with the same title, goal, client, prompt, and author as the document. The other view found the opened ticket without a manual refresh. The event-checking journey passed in 5.02 s, with 58 ms from the confirmations through both exits. The final 44-journey macOS suite also passed in 15.06 s.

The independent Go filesystem test paused both real `TicketService.Open` requests after their initial existence checks, then released both into the exclusive directory operation. Ten repetitions passed with one durable document and one canonical event each. Native verification passed 57 inventory and registry tests, eight repository-domain tests, 116 terminal laws with one existing live-store ignore, and 21 ticket tests. Ajv validated the independent action and journey contracts with 49 assertions.

The Windows GNU production cross-check passed in 8.30 s. No Windows PTY run was made. The final musl binaries ran in an isolated 1,536 MiB ARM64 Linux guest under the normal host admission gate. The event-checking bilingual journey passed in 4.34 s and both confirmed opens settled in 56 ms. The virtualizer exited successfully and the guest emitted `SEMIO_LINUX_DASHBOARD_HUMAN_PASS`.

## Keyboard cancellation before opening

The bilingual journey now presses Escape at the real repository-write confirmation in each client. The form returns with the title preserved. Before either view confirms again, the observer verifies that the supervised task list is empty, the dated ticket tree is absent and the private coordinator has received no event. Pressing Enter then reopens the confirmation, and the original two-client race still produces exactly one canonical ticket and one event with the winning prompt. The macOS standalone PTY passed this expanded journey in 5.32 s. The two eventual confirmations settled in 71 ms.

A fresh standalone build with SHA-256 `4343366a566a67d203353719cb31a7f4047247392c44aedd50ef738b4c76349d` passed the same journey in 5.20 s and also passed the live ticket-task launch, running Stop during disconnection and stranded-launch recovery journeys. The real Stop reached the exited row in 561–564 ms. A stranded launch reached process output in 576–589 ms after reconnect.
