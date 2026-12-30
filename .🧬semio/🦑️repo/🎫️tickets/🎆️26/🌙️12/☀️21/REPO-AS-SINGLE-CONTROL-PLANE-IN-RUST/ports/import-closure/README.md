# Why the task graph always reads as outdated

22 December. The conformance provider `input-precision` names one entry file, but its import closure holds 4,038 files with 30.5 MiB of text. The capture policy allows 16 MiB, so the capture of the implementation answers "unavailable", and without that identity no sealed generation can count as current. The snapshots of 10:30 and 14:51 already have 30.4 MiB.

One import carries 30.2 MiB: `📥️inputs/🎯️precision/🟦️.ts` takes a language function from `⚙️operations/📖️help/🟦️.ts`, which imports the build backends and through them nearly all of the library.

Repair (a571d67122f5a1412, turn 3b): the language functions get their own small module; a law keeps every provider's closure well below the limit and names the heaviest edge; the refusal names limit, provider, size and file.

`closure.py <tree> [needle] [--edges]` recomputes the figures.
