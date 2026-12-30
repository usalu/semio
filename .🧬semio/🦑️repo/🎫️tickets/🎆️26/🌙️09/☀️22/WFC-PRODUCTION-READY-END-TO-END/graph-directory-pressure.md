# Graph directory quota recovery

The graph inference collector now runs the existing nonwaiting exclusive optional recovery after its ordinary scans when fresh quota-aware space remains below target. Its maintenance call consumes the partition receiver even when custody is busy, so the collector closes that receiver, opens the existing partition again and reports a fresh measurement; busy custody is explicitly reported and retained. Dry runs never invoke the exclusive recovery. The result inside maintenance also uses a fresh backend measurement.

Portable schema-validated scenarios and an independent SQLite decision oracle cover over-quota success, a held writer, dry-run, sufficient space, and reporting from the reopened receiver. Focused Bun tests passed (7 tests, 74 assertions); the command and storage modules imported successfully. No live cleanup or build ran.
