# Dashboard Launch Previews

Browsing targets, painting the form and accepting its values used the registry operation that checks whether all manifests behind a published build graph still match their recorded hashes. That operation can read the entire manifest set once for every preview repaint. Its result affected only the graph-reuse environment setting. The terminal's actual start had already been using the explicit launch policy without graph reuse.

The launcher now uses that same policy for its previews and for validating the form. It still resolves the selected target, flags and parameters, and shows the same command line. The registry operation that authenticates a graph for callers that request reuse retains its existing behavior. Ticket declaration checks and launch custody remain with the actual start.

The headless PTY fixture makes 768 physical project declarations and a retained build graph in its private workspace. It drives 14 cursor moves, End, and Enter through the real keyboard path, then compares the actual command preview and form against the portable fixture in English and German. Ajv validated the fixture and SQLite independently reproduced the final command identity. Both independent tests passed with 50 assertions.

The optimized before executable was `13d2fa7c0710174f537fb44550163968a46d9ce1c7c0b9fbe503f1ac876c7afb`. The updated executable was `4868666d48f25288815dc39cdc1e4c4142ca76c15855044a1695b00f3c020045`. Across three paired runs, median time for the navigation burst and last preview fell from 151 to 50 ms in English and from 141 to 51 ms in German. Opening the corresponding form took median 89 to 51 ms and 51 to 46 ms, respectively. All six updated language samples met the 125 ms budget. The driver was portable-pty and screen output was read independently through vt100.

The full macOS suite passed all 51 PTY journeys on the exact frozen executable in 161.89 seconds, including the new keyboard-burst scenario and the existing start, monitor, and cancellation journeys. No interactive public dashboard was launched.
