# Procedural trial smoke harness

`poc-smoke.mjs` serves an assembled trial directory on loopback and checks the interactive 2D Demo, a Width edit from 30 to 31, the independent four-edge canvas contrast oracle, and browser runtime and network errors. It accepts trial builds and does not assert release persistence, exports, offline behavior, or 3D.

Run after trial assembly with `repo tools exec --light node -- <ticket>/poc-smoke.mjs <ticket>/🗑️generated/poc`. Syntax and import checks only do not prove browser behavior.
