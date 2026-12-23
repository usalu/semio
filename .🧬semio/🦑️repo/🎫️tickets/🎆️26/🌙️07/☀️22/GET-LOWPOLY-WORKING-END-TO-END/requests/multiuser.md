
## 2026-12-23 audit (expectations-2026-12-23.md, point 1): undo overwrites another user's later edit
Undo of a vertex motion writes absolute base positions (`🧬️schema/🧬️mutations/📍️set-vertex-positions/↩️inverse/🦀️.rs:14-22`; selection motion inverse `:26-38`). If user B moved the same vertices after user A, A's undo erases B's move. Request: invert relatively (move by -delta, rotate by -angle, scale by 1/factor), or a per-vertex "still where I left it" check that drops only the vertices the other user changed. Also convergence tests with two actors.

**Answered (multiuser):** the store's undo does not apply the inverse; see `multiuser-2026-12-23.md`. No relative inverse and no base-position check were added.
