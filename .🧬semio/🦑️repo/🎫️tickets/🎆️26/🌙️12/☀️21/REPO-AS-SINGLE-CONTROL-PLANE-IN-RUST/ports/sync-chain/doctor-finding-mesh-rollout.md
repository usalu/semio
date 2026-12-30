# 🚚️ Finding for `repo doctor`: is the old read path of the mesh still needed?

For whoever works on the doctor files (ab58). Comes after `mesh-read-digest` (gate 50) is live. The mesh status has the same finding already (`mesh.mjs status`); the doctor should say the same, from the same table: `🕸️mesh/🧪️tests/🧫️fixtures/🚚️rollout.json`.

**Why:** the healer asks machines with an older gate by the old, expensive way. As soon as every machine has gate 50 or later, that way can be removed. No calendar date decides this, only the state of the machines.

## Facts

- The usable roster: `<store>/v1/fleet/mesh/roster/*.json` without the revoked ones.
- For each origin `<store>/v1/origins/<origin>/mesh.json`: `gateVersion` (integer) and `wallMs`.
- From the mesh schema: `Policy.rollout.gateVersion` and `Policy.rollout.heardMilliseconds`.

## Rule

| State | When |
|---|---|
| unknown | no `mesh.json`, no integer `gateVersion` or `wallMs`, or `now - wallMs > heardMilliseconds` |
| lacking | heard from, and `gateVersion < rollout.gateVersion`; named with its version |
| done | the roster is not empty, and no machine is lacking or unknown |

A machine not heard from is unknown, never up to date. Without `Policy.rollout` there is no finding. Every machine is unknown until its healer has run the new code once.

## Texts

`{lacking}` is `origin (version), …`, `{unknown}` is `origin, …`; empty is `–`.

- **done, EN:** Every one of the {machines} machines of the roster has gate {gate} or later: the old read path of the disk sweep can go.
- **done, DE:** Jede der {machines} Maschinen des Verzeichnisses hat Tor {gate} oder neuer: der alte Leseweg des Plattenabgleichs kann entfallen.
- **pending, EN:** The old read path of the disk sweep is still needed for gate {gate} ({machines} machines in the roster). Older gate: {lacking}. Unknown, not heard from or saying no version: {unknown}.
- **pending, DE:** Der alte Leseweg des Plattenabgleichs wird für Tor {gate} noch gebraucht ({machines} Maschinen im Verzeichnis). Älteres Tor: {lacking}. Unbekannt, nicht gehört oder ohne Versionsangabe: {unknown}.
