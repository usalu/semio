# 📏️ Type check in the gate's records (from lean-builds, 31 December, 05:16)

| Step | Time | Memory | Seconds |
|---|---|---|---|
| `gate-typecheck`, TypeScript 5.9.3 | 27 to 29 December | median 4,213 MB, highest 5,783 | median 178 |
| `typecheck-loaded-beyond` | 31 December, 02:37 to 04:10, nine runs | 2,277 to 3,073 MB | 57 to 332 |

Different selections of files: no clean before and after. Target for a step on a worker: 1,536 MB so that two fit, 2,048 MB for one alone; the type check is above both.
