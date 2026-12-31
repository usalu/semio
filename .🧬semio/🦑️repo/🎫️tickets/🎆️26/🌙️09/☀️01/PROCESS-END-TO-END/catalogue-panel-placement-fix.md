# Catalogue panel placement capture

The visible Catalogue row for Generic Saw — Cut emits placeCapability with machine and capability IDs. The row is rendered in a panel. A panel view has no window ID, so the former default retained transient target captured no Workpiece authority. PlacementWork nevertheless resolved the sole Workpiece and emitted its placement transient; typed-operation publication requires the exact captured authority. The same action is emitted by the artifact context menu.

Both Process editor implementations now declare a retained transient target for PlaceCapability using the same exact-address-or-sole-Workpiece resolver used by arming. Zero or multiple unaddressed Workpieces and invalid addressed windows remain untargeted. Other commands keep the framework default. This change does not add a visible control.

The language-neutral panel-placement-target.json covers sole, ambiguous, absent, explicitly addressed, wrong-kind, and stale window rosters. The Rust interaction test consumes it against the actual editor hook and rejects targeting for an unrelated command. A separate mounted test dispatches the panel projection and checks the Workpiece utility effect and transient lane. These native tests were added but not compiled or run because the release compiler is reserved.

The independent Bun test in this ticket passed all six fixture cases (one test, six assertions); it checks the fixture law and is not a substitute for executing the native implementation or browser host. The coordinator is extending that oracle with SQLite.

For current artifact acceptance: open Catalogue, select enabled Generic Saw — Cut (Allgemeine Säge — Schnitt in German), confirm a finite preview segment in the Workpiece, cancel with Escape, and confirm selection works afterward. Also exercise explicit-address and ambiguous two-Workpiece cases. A freshly emitted artifact must include this source change before smoke results apply.
