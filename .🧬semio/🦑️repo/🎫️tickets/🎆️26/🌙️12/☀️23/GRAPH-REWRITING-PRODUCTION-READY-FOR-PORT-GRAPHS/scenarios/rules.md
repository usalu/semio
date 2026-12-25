# 🧩️ Scenario rules on the shipped Puzzle 2D examples

Rules in record form: `rules/*.json`. Conditions and assignments use `../expression-language.md`.
Numbers: `python -B verify.py` (plain Python, no Semio code; writes nothing). `make_rules.py` writes the rules, `expressions.py` is an own evaluator of the language, `crosscheck.py` compares 01, 02 and 06 with the Puzzle 2D oracle of the repository (all agree).

Sizes are nodes/edges. Concrete Forest: 1/0 (one seed, 11 free handles `v0`-`v10`). Nakagin Capsule Tower: 180/179 (no free handle).
"Matches" counts the matches on the start document. "Puzzle" is what the `rewrite:in` adapter publishes. "Preview" is the engine on the same graph, where a created node has only the ports the rule draws.
Nothing here has run in the Rust engine; the expression language crate did not exist when these were written.

| Rule | Start | Matches | Applied | Puzzle result | Preview result |
|---|---|---|---|---|---|
| 01 forest sprout | forest | 1 | 1 | 2/1 converged | 2/1 |
| 01 again | result of 01 | 1 | 1 | 3/2 converged | |
| 02 forest vine | forest | 1 | 25 | refused `step-limit` at 26/25, document stays 1/0 | 2/1 converged |
| 03 forest taper | forest | 1 | 3 | 4/3 converged | 4/3 |
| 03, `minimum` 0 | forest | 1 | 6 | 7/6 converged | 7/6 |
| 04 forest crown | forest | 1 | 1 | 3/2 converged | 3/2 |
| 05 replace capsule | tower | 16 | 16 | 180/179 converged | 180/179 |
| 05, new kind `Capsule L` | tower | 16 | 0 | refused `incompatible-kinds`, 180/179 | 180/179 converged |
| 06 remove Capsule P | tower | 11 | 11 | 169/168 converged | 169/168 |
| 07 prune leaves | tower | 159 | 20 | 160/159 converged | 160/159 |
| 07 `exhaustive` | tower | 159 | 179 | 1/0 converged | 1/0 |
| 08 insert storey | tower | 14 | 1 | 181/180 converged | 181/180 |
| 08 `all` | tower | 14 | 7 | 187/186 converged | 187/186 |
| 08 `exhaustive` | tower | 14 | 14 | 194/193 converged | 194/193 |
| 09 undock slot | tower | 16 | 16 | 164/163 converged | 164/163 |
| 10 refill slot | tower | 0 | 0 | 180/179 converged | 180/179 |
| 10 after 09 | result of 09 | 16 | 16 | 180/179 converged | 180/179 |
| 11 shift by kind | tower | 33 | 33 | 180/179 converged | 180/179 |
| 11, `prefix` `Capsule ` | tower | 154 | 154 | 180/179 converged | 180/179 |
| 11, condition with `in` (J, L) | tower | 59 | 59 | 180/179 converged | 180/179 |
| 11, `prefix` `Capsule X` | tower | 0 | 0 | 180/179 converged | 180/179 |

## 🌱️ 01 Forest sprout (grow at a free handle)

Purpose: add one piece at the free handle `v0` of a forest piece.
Surprise: applying it again does not report "nothing to do"; the new piece has its own free `v0`, so the chain grows by one. Handle `v0` (`b-l`) connects to `v1` (`b-l-m`) of the new piece; which handles may connect is checked only by the board, not by the rule.

## ♾️ 02 Forest vine (never terminates by itself)

Purpose: repeat 01 until a limit stops it.
Surprise: the two executions disagree. The editor preview stops after one step as `converged`, because the drawn new node has only `v1` and therefore no longer matches. On the board the new piece gets all 11 handles, the rule runs to the step limit of 25, and the whole run is refused: nothing is applied.

## 🌲️ 03 Forest taper (bounded growth, parameters `minimum` 12, `shrink` 4)

Purpose: grow a chain whose pieces get smaller until the radius reaches `minimum` (24, 20, 16, 12).
Surprise: the radius is the generation counter, because Puzzle 2D refuses custom properties. Removing the radius assignment does not make the chain endless: the new node has no `radius` inside the running rewrite, the condition is then false, and the run ends after one step as `converged`. A typo such as `s.radus` does the same without any message.

## 👑️ 04 Forest crown (branch and mirror, parameter `spread` 60)

Purpose: add two pieces at `v7` and `v9`, mirrored left and right above the seed.
Result on the forest: seed at (230.7, 93.5), new pieces at (170.7, 33.5) and (290.7, 33.5).
Surprise: assigned positions bypass overlap avoidance, so a small `spread` stacks the pieces. The handle angles play no part in where the pieces land. The two "free handle" conditions need two forbidden groups; the editor cannot create the second one (`findings.md`). With one group, a forest whose seed already uses `v7` gives 2 matches instead of 1.

## 🔁️ 05 Replace a docked capsule

Purpose: swap the `Capsule Backslash` docked at `sl0_d0` of a tambour for a `Capsule J` on the same connection.
Surprise: it is a deletion and a creation, so ids change and every property that is not assigned is lost (here only the name is carried over). 3 of the 16 new capsules are not put where the old ones were, because overlap avoidance moves them. It needs one rule per slot name. `Capsule L` in its place is refused: its handle kind only fits left tambour handles.
`rules/proposed/retype-j-to-l.json` is what a user would draw (change the kind, keep the node) and what the record cannot express today.

## ✂️ 06 Remove Capsule P (leaves of one kind)

Purpose: delete all capsules of one kind together with their connections.
Surprise: the connections are not drawn in the rule; the dangling policy `delete` removes them. The rule also deletes a `Capsule P` that is not a leaf.

## 🍃️ 07 Prune leaves (`degree(c) = 1`)

Purpose: remove one leaf under every node that has one.
Surprise: 159 matches but 20 deletions, because two matches that share the parent overlap although the parent is only kept. In `exhaustive` mode the rule eats the whole tower from the leaves up and leaves only the `Base`.

## 🏗️ 08 Insert a storey into a connection (parameter `gap` 100)

Purpose: put a new tambour into the middle of a connection between two stacked tambours that are far enough apart.
Surprise: the storeys above do not move. `all` handles 7 of 14 connections, because neighbouring connections share a tambour and the choice is greedy, not largest. `once` picks its connection by the order of the variable names: with lower `a` and upper `b` it is the one above `t_f5_b_c1`, with lower `z` and upper `a` the one above `t_f6_b_c0`. The new tambour gets the handles of the first tambour in the document (10; other tambours have 9).

## 🧹️ 09 Undock slot

Purpose: free the handle `sl0_d0` of every tambour.
Surprise: tambours of the first and last storey have other kinds (`First Storey Tambour`, `Last Storey Tambour`) and are untouched.

## 🚧️ 10 Refill slot (a forbidden pattern stops growth)

Purpose: dock a `Capsule Backslash` at every tambour whose `sl0_d0` is free, and do nothing where something is already docked.
Surprise: on the shipped tower it has no match; the editor should say "forbidden by `docked`". After 09 it restores the size (16 steps). If all capsules of the new kind had been removed first, the board would refuse `unknown-kind`: the shipped document carries no kind catalogue, so a kind exists only while a node of it does.

## ↔️ 11 Shift by kind (parameters `prefix`, `offset`)

Purpose: move all nodes whose kind starts with `prefix` sideways by `offset`.
Surprise: it is relative, so applying it twice moves twice. A wrong prefix is no error, only "no match". In `exhaustive` mode the condition stays true and the run can only end at a limit.
