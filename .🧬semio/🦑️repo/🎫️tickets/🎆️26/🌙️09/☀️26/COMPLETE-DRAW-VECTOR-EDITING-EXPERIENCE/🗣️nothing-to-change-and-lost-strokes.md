# 🗣️ "Nothing to change" and cancelled gestures (27 December, by reading; nothing built)

## 1. "Nothing to change": the answer does not carry it

The host gets, per command: `historyPatch`, `requestedEffects`, `uiScope`, `output`, `diagnostics`, `fault` (`InvocationResponse`, `PluginOperationCompletion`). That is not enough to say "nothing happened":

- a started job (`spawn-job`) is taken out by the effect router before the answer;
- selection, tool, window config and view changes are applied inside the program (`invertSelection`, ungroup's new selection): no effect, no history;
- `uiScope` says what to repaint, not what changed.

So the program has to say it. **Contract list:**

| # | Where | Change |
|---|---|---|
| 1 | typed operation terminal publication (core) | one field `changed: false`, set only when the command emitted no mutation and no effect (job, notice, download, clipboard included), and its session state (selection, points, tool, window config, camera) compares equal before and after |
| 2 | wire + `InvocationResponse` / `PluginOperationCompletion` | carry the field; absent = changed |
| 3 | manifest | a command may name its own word for "nothing" or `silent` (copy: silent, its clipboard effect already keeps it out) |
| 4 | host `program-dispatch` (the return after `completion`) | person's command, `changed === false`, no fault, no notice: "Nothing to change." / "Es gibt nichts zu ändern." |

Laws: ungroup with no group → sentence; copy → none; a slow import → none (spawned job ⇒ changed); zoom at its limit → its own word. **Proposal for zoom:** the program emits a notice "Largest zoom reached." / "Smallest zoom reached." ("Größter Zoom erreicht." / "Kleinster Zoom erreicht."), so the general sentence never shows for view commands. No waiting time anywhere.

## 2. A cancelled gesture with a drawing tool

Sources of a cancel (`🖼️canvas/🎨️react-renderer`): `pointercancel`, `lostpointercapture`, `pointerleave`, a second finger (pinch), palm rejection, the tab going hidden. Escape goes another way (`cancelGesture`). `🗂️layers-session` `pointerCancel` handles both alike and says nothing.

| Gesture | Proposal | Why |
|---|---|---|
| pencil, brush, eraser stroke | **keep** what was drawn (release at the last sample) and say "The stroke ended early." / "Der Strich endete früher." | the drawing is the work; one undo removes it |
| shape drag | **drop** and say "The shape was not drawn." / "Die Form wurde nicht gezeichnet." | size is the intention; half a drag is a wrong shape |
| move or transform drag | **drop**, say "Move cancelled." / "Verschieben abgebrochen." | objects return to where they were |
| pinch or second finger during any of these | drop, no sentence | the person started another gesture on purpose |
| Escape | drop, no sentence | the person asked |
| pen draft | keep the draft as now | it already survives |

Under 6 px of travel nothing is kept or said (`lost-gesture` already uses that bound). To build: `pointerCancel(reason)` from the renderer, the three cases in `🗂️layers-session`, laws per row.

**Stand 27.12. 17:2x:** Abgebrochene Gesten sind gebaut (t77, angewendet). `changed: false`: Kern- und Drahtliste gemeinsam als t78, NICHT angewendet (erst nach dem Probebau; ändert das Rahmenlayout). Kein Manifestwort nötig (Kopieren erzeugt einen Effekt, gilt also als geändert). Offen: Kernlaw, Host-Law für den Satz (ungroup ohne Gruppe = Hinweis, Kopieren = keiner, langsamer Import = keiner, Zoomgrenze = Hinweis des Programms).

**Stand 27.12. 17:21**
- Host-Law für den Satz steht in t78 (program-dispatch, 6 Fälle; in einer Überlagerung rot ohne Code, grün mit Code). Beschriftung liegt jetzt in `🚀️program-dispatch/🔣️.json`.
- Rote Canvas-Laws ohne t77 (Überlagerung mit den Sicherungen): dieselben 3 Fehlschläge, also nicht von t77.
- `capture-cancel`: das Law war veraltet (ein festgehaltener Zug läuft beim Verlassen der Fläche weiter; so seit dem Commit von 04:35, auch vom `touch`-Law verlangt). Law angepasst, 1/1.
- `input-contract` 48/50, offen: (a) Linksziehen: das Law setzt ein Sitzungsfeld, das der heutige Umbau durch Meta-Werte ersetzt hat; Verschieben per Meta funktioniert (geprüft). (b) Kameraherkunft: die Fixture hat seit 16:33 `activityCases`, das Schema im Law lässt das nicht zu. Beides spürt niemand.
