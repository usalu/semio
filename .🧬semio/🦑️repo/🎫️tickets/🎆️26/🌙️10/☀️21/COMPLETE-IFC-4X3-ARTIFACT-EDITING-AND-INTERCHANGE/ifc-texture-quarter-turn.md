# Ticket-local IFC texture quarter-turn candidate

`ifc-texture-quarter-turn-overlay.ts` layers on the exact R370 source-owned composition postimage `46207b1072203606e89483c5ee37be8dc64f97726fb5a39f9c0e2e8923abfe4a`. It retains the pre-existing zero-turn route, and admits 90, 180 and 270 degree turns only with both explicit canonical right-handed axis references, exact source STEP operands of -1, 0 or 1, exact zero origin, existing bounded integer scale, existing both-sided surface ownership and both authored repeat flags. The original source scan and changed-record refusal remain in force. It uses a typed scale/turn pair internally and rotates unwrapped UVs after scaling, without mutating IFC source. Reflections, omitted rotated axes, rounded or underflow impostors and nonzero origins refuse.

The schema-backed neutral cases, Ajv and independent Three.js matrices passed one case / 49 assertions in `20261231T193527540Z-54704-egl53m`, including all three turns, existing zero-turn behavior, missing repeat, omitted axis, reflection, rounded direction and underflow-origin refusals. The virtual full-source TypeScript check passed `20261231T193535125Z-56355-w6bawg`; its zero plan count reflects a ticket-only overlay, not zero files checked. This validates composition payload coordinates, not actual Canvas rendering or packaged browser behavior. No browser, ordinary source, frozen registry, R371 recipe or release was changed.

## R372 candidate and prepared browser probe

`ifc-standalone-r372-portable.ts` composes the isolated quarter-turn source over the current R371b virtual signed and PnIndex source. A fresh base build matched R371b manifest `d6244cfcf64412902859872414c5585f2a51511d50d39fde3ef907c3755b5df7` in `20261231T193650258Z-73628-8fdx5n`; the recipe additionally pins the PnIndex source postimage. Strict virtual checking passed `20261231T193718054Z-80161-b27z9s`. Two independent R372 builds were byte-authenticated in `20261231T193751157Z-87543-hvw27z`: ten assets, 7,014,827 bytes, manifest `42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6`, normal `🗑️generated/r372-a` and authenticated `🗑️generated/r372-auth`.

`ifc-texture-quarter-turn-browser.test.ts` is prepared for the authenticated candidate. It derives six in-memory IFC fixtures from the existing signed texture authority, adds explicit right-handed 90/180/270 degree axes, checks 16 analytic pixel samples for each type and placed preview, and compares each complete native download to its source bytes. Transpilation and unique fixture anchors passed `20261231T193855236Z-1632-y5h0uu`. It was initially queued for capacity; the completed child result is recorded below. When capacity is available, run:

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/ifc-texture-quarter-turn-browser.test.ts' --language=en
```

The focused browser result below is not full release qualification; no existing fixture, R371/R370 recipe, ordinary source or registry was changed.


## Focused browser receipt

In managed serial receipt `20261231T192749548Z-65821-us9lsa`, the authenticated R372 quarter-turn child passed one test / 26 assertions in 4.95 seconds. It exercised the three right-handed quarter turns in type and placed previews and checked exact native export. The same parent receipt exited 1 because the separate mixed-wrap canvas experiment failed at a clip seam (alpha 192 rather than 255). The child pass is not a successful combined receipt or full release qualification.
