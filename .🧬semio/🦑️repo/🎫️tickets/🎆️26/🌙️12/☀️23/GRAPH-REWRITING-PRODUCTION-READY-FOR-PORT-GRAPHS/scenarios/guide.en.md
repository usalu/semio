# ♻️ Rewriting editor: user guide

Status: describes the editor as designed. Items marked † depend on labels, keys or behaviour that are not final. Nothing here was tried in the running app.

A rule is one drawing of nodes, ports and connections. Each element has a role that says what happens to it.

## 🖼️ The windows†

| Window | What it shows |
|---|---|
| LHS | what the rule looks for: kept, deleted and forbidden elements |
| RHS | what is there afterwards: kept and created elements |
| Before | your graph with all matches |
| After | the result, step by step |
| Parameters | strategy, limits, parameters |
| Jack† | the rule as text |

LHS and RHS are two views of one rule. Moving a kept node moves it in both.

## ✏️ Draw a rule

1. Add a node: Shift+N†, or drag a kind from the catalogue. Or select nodes in Before and choose "Create rule from selection" (Shift+R†). This replaces the current rule.
2. Set its kind in the Inspection panel. Empty means any kind.
3. Add ports with "Add port". The name must be exactly the port name in your graph (on Puzzle 2D for example `v0`, `sl0_d0`, `link`).
4. Connect two ports by dragging. "Add connected node" (Shift+E†) adds a neighbour.
5. Switch "Directed" off if the connection may run either way.

Kind, ports and connection kind of a kept element are the same before and after. Changing them on RHS also changes what the rule looks for.†

## 🎭️ Roles

Select elements and use the context menu or the keys†.

| Role | Key | Mark | Meaning |
|---|---|---|---|
| Keep | Shift+P | solid, equals | must be there, stays |
| Delete | Shift+D | dashed, minus | must be there, is removed |
| Create | Shift+C | wide, plus | is added |
| Forbid | Shift+F | dash-dot, cross | must not be there |

Deleting a kept element on RHS turns it into "Delete". Deleting on LHS removes it from the rule.

All forbidden elements form one pattern†: the rule is blocked only if all of them are present together.

To say "this port is free", add a forbidden node, connect the port to it and switch "Directed" off. This does not see a connection to another node of the same match.

## 🧮️ Conditions and new values

The condition filters matches. An assignment sets a property of a kept or created element (`radius=s.radius - 4`).

- Read values with `variable.property`, parameters with `$name`.
- `= != < <= > >= in and or not`, `+ - * / %`, text in `'quotes'`.
- `degree(n)` counts the connections of a node. Also `min max abs floor ceil round length contains startsWith endsWith coalesce`.
- A missing property is `null`. A mistyped name is therefore not an error: the condition is just not true, and assigning `null` removes the property.†
- All values are read from the graph as it was before the step.

## 🔍️ Check the matches

Before marks every match. Step through them with Alt+Left and Alt+Right† or show all.

If there is no match, the editor says why†: it names the reason (no element of that kind, port missing, not connected, two variables would need the same element, condition false, forbidden pattern found, connections would be left hanging), marks the element of the rule it could not place and the part of your graph it had found.

"Why" is only shown when there is no match at all, not when there are fewer than you expect.†

## ♟️ Strategy and limits

| Strategy | What happens |
|---|---|
| Apply once | the selected match, else the first |
| Apply to all matches at once | as many matches as fit without sharing any node or connection, kept ones included |
| Repeat until no match remains | one step after another |

"First" follows the ids of your elements, ordered by the variable names of the rule.

Limits: steps (1,000), size as nodes plus connections (16,384), matches (4,096). A run that reaches one stops and keeps the last valid graph. A growing rule needs a reason to stop: a forbidden pattern, or a value that shrinks towards a limit in the condition.

## ⏯️ Watch the steps

After shows the result while it is computed. Use "Previous step", "Next step" (Alt+Down, Alt+Up†) and "Show result". "Cancel preview" (Shift+X†) stops, "Run again" restarts. Every edit starts a new preview; the old one is labelled "Outdated" until the new one arrives.

The line above the result names how the run ended: finished, step limit, size limit, match limit, cycle, cancelled or refused.

## ✅️ Apply

"Apply to graph" (Ctrl+Enter, on macOS Cmd+Enter†) writes the shown result into the working graph as one change. Undo takes it back. For a run that did not finish you must confirm "Apply unfinished result anyway".

## 🧩️ Use a rule on a Puzzle 2D document†

1. Connect the output "Rewrite rule" of the rewriting editor to the input "Rewrite Rule" of the Puzzle 2D document.
2. The rule runs on the board and is applied at once, as one change you can undo. There is no preview on the board.

Differences from the preview:

- Created pieces get all handles of their kind, not only the ports you drew. A repeating rule can therefore run longer on the board than in the preview. Draw every port a later step needs.
- Inside the running rule a created piece has no radius or icon unless you assign it.
- The node kind must already be on the board or in its kind catalogue.
- Each handle takes one connection, and handle kinds must be compatible.
- Ports of a board have no direction: leave the port direction open.
- "Apply once" takes the first match; a match selected in the editor is not passed on.
- If a run does not finish, or a single change is refused (locked element, occupied handle, limit), nothing at all is changed.
- A created piece without assigned position is moved to a free spot nearby.
