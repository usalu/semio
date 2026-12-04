# Ticket-Backed Dashboard Tasks

## Human Workflow

The red pseudo-terminal test opened a dashboard before the first ticket arrived in an existing dated directory. The warm launcher never found the new ticket command. Command discovery previously refreshed at dashboard startup or when the developer manually refreshed the full inventory. The standalone command listing could also reuse an empty snapshot after the first ticket arrived or retain an old listing after a child was added beneath an existing ticket.

Opening the launcher now checks the ticket namespace in a cancellable background job. The job reuses the known project and graph facts and refreshes the ticket declarations only when their physical directories, ticket documents, or command files change. It observes empty date folders and existing ticket folders so first and child tickets are discoverable. Nested ticket identities round-trip through the Rust registry and match the authored command identity schema. An exact ticket launch checks the displayed ticket and command file versions before submitting the start. If either changed, the dashboard rejects the stale selection, refreshes the listing, and asks the developer to review it. Task supervision, input, output, stop, and history use the established daemon session.

Ticket commands still come from the ticket's `🎮️commands.json` declaration. The launcher offers no dedicated command-definition form. Its freshness check runs when a launcher opens or when starting a visible ticket command detects a change.

## Verification

The standalone macOS ARM64 journey used the real workspace inventory, an actual stored ticket declaration, the immutable task script, and the dashboard daemon. In English and German it launched the exact ticket command, saw real output, sent input and checked the echo, and stopped the exact session. It then closed the ticket while a second launch form was open. The dashboard refused the stale action, removed its launch choice, and preserved the exited session with no second launch. `portable-pty` drove the terminal, and `vt100` read its screen. The focused run took 5.25 s and all 43 macOS PTY journeys passed in 15.07 s. Opening the launcher and typing the full ticket command took 766 ms in English and 757 ms in German.

The native inventory and registry test package passed 57 tests, including first-ticket discovery from an empty date, nested ticket arrival, scoped refresh without project walking, and detection of a changed command owner. The 116 enabled terminal laws passed. The independent Ajv check produced 41 assertions against the journey and registry schemas. The Windows GNU production cross-check passed in 3.11 s. Windows PTY execution remains unverified.

The final musl binaries also ran in an isolated 1,536 MiB ARM64 Linux guest under the normal host admission gate. The focused bilingual PTY journey passed in 6.60 s, the virtualizer exited successfully, and the guest emitted `SEMIO_LINUX_DASHBOARD_HUMAN_PASS`. Opening the launcher and typing the full ticket command took 775 ms in English and 718 ms in German.
