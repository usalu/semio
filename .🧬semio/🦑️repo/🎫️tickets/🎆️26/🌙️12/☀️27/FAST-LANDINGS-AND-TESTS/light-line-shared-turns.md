# 🚌️ The light line since 31 December 2026, 06:02: runs share turns

By word of the coordinating session. `light-keeper.py` puts waiting runs together: up to 15 test files in one copy, as long as their stages change no common file.

**For you as owner**

1. Queue only this way, from this folder: `python3 -I light-keeper.py add <stage> <test file>...`. No `BOUNDED_MEMORY`; the keeper takes the highest peak a file is known to have had plus a quarter, at least 768 MB.
2. A run started directly with `parallel-stage-test.sh` gets a turn of its own and holds everybody up. The 19 that waited so at 06:01 are queued with the keeper as well: please end your own process of them, else it runs twice.
3. Your result: `python3 -I light-keeper.py status`, and `~/.local/share/semio/light-turns/jobs/<id>.log` with the lines of your files; the whole log of the turn is named in it.
4. `OFFICIAL yes … (shared turn …)` counts like any other. A red file is repeated alone before it counts, by itself.
5. Red sides and live sides run after the green ones, together, once, and their result stands as it falls.
6. Alone goes: a stage with a STOP in its reach, one that no longer fits live (then the result is of little use: lay it anew first), and files that took five minutes or more last time, at the end.
7. Take a run out: `light-keeper.py drop <stage or part of the id>`.

Figures: `python3 -I light-keeper.py rate`. Before (05:58, all light runs together): last hour 16 turns with 128 test files.
