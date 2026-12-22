# Cache reset capacity class

The protected cache-reset recovery route bypasses graph planning but was still sized as a generic run with a 2,304 MB minimum and inherited planning forecasts. The exact canonical cache-reset plans now use the existing maintenance operation (768 MB, 640 MB minimum and prerequisite admission), exclude planner phases, and cannot be recast to a task-plan reservation. The actual inactive reset owner and exclusive custody remain unchanged; unrelated targets retain their prior classes.

Language-neutral cases and a SQLite oracle verify the exact parser selection, while a genuine isolated host-capacity gate test observes a 768 MB reservation. Run 20261221T011851715Z-20458-20ihxd passed two tests with 15 assertions. The coordinator independently observed a new owned reset reach the real maintenance admission and reset opening; this does not assert that reset completed.
