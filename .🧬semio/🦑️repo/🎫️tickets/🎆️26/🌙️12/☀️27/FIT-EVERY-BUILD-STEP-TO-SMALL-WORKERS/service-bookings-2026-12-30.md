# 🎟️ Bookings of the resident services (30 December, 22:13)

**In short:** builds are **not** started on memory that is not there. `grants.json` has two figures per grant: `reservedMegabytes` and `bookedMegabytes`. The gate subtracts the **booked** one, and it follows the use. What stands still on m02, m06 and m08 is the reservation.

Read only; published records; nothing ended. `H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`. "Inferred" is marked.

## a) The rule

| What | Where |
|---|---|
| Booked = what the gate charges (`hostChargeViewV1`) | `H/🏆️published-grants/🟦️.ts:15-23` |
| For a retained grant: the larger of its charge and what its tree holds | `H/📏️decision/🟦️.ts:776-781` (`committedHostMegabytesV1`) |
| A resident MCP server's reservation is lowered to use + margin, never above what was admitted | `H/🎫️gate/🟦️.ts:459-463` (`levelledHostMegabytesV1`), applied at `:776` |
| Margin **128 MB** | `L/🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json:98`; given only to services (`L/…/🌡️host-capacity/🟦️.ts:188`) |
| Who runs it | **the holder of the grant itself**, in its heartbeat; not the guard, not another gate |
| How often | every 15 s; from 60 s of age and 3 readings on |

It works in both directions, but only between the use and the admitted amount: `min(admitted, use + 128)`.

## b) Why it looks different on m02, m06 and m08

| Machine | Reserved | Use | Booked | What it is |
|---|---|---|---|---|
| m10 (the normal case) | 456, 356, 354 | 328, 228, 226 | = reserved | levelled: use + 128 |
| m02, all 8 | 323 | 555 to 569 | = use | the use is above the admitted 323; the reservation may not go higher, the booking does |
| m06 | 405 for four, 663 to 666 for one | 405-rows use 426 to 570; the other 538 | = use | the same; the large one is levelled (538 + 128) |
| m08 | 938 (graph service 1,536) | 268 to 368 (275) | use + 22 (+256) | **not levelled at all**; the booking still follows the use |

- So on m02 the sum "2,584 reserved, 4,431 used" is true, and the gate counts 4,415: nothing is missing.
- On m08 the "660 MB too much each" is in the reservation column only; the gate counts about 300 per server.
- **m08, why not levelled (inferred, not provable from the records):** the step exists only in the TypeScript gate (nothing in Rust), so a holder that runs the native gate or older code does not level. The servers are 0.2 to 5.7 hours old, all started after the rule was written; m08's own tools are marked as behind (`promoted.json`, `behindSinceMs` 22:03).
- Not explained: why m08 books exactly 22 above the use.

## c) Does the use move while the reservation stands? Yes

m02 at about 22:07 and 22:13: use 568, 567, 566 then 569, 559, 557; booked follows; reserved 323 both times. m08: one server's use went from 319 to 275 and its booking from 575 to 531; reserved 1,536 both times. m10: use and reservation move together.

## One real consequence, on m02 and m06 (read, effect inferred)

The guard protects an idle service only while its tree stays **within its reservation** (`H/🛡️warden/🟦️.ts:569-572`; the reservation is what it reads as `serviceMegabytes`, `🔁️loop/🟦️.ts`). Servers that grew past the admitted amount lose that protection and may be picked under memory pressure.

## d) The smallest cure

In `levelledHostMegabytesV1`, one rule for both directions: after the warm-up, **reservation = use + 128, also above the admitted amount** (one expression instead of `Math.min`). Never below the measured use; nothing changes where the use is lower. It takes nothing that is not already taken. The sums of the gate stay as they are today; the protection comes back.

**It does not reach services that run.** Each holder keeps the code it was started with; the next start has the cure. The native gate does not level at all, which is for the native release list.

No stage yet.

## Addition: the history of the rule, and the two other explanations (checked 22:30)

- "Use + 128" is the stage `mcp-level`, **landed 24 December 19:20** (`mcp-level-stage-20261224T192017-df2119`, `result-landings-2026-12-24.md:12`), after `resident-charge`. `resident-servers/🟦️.ts` was changed again today at 20:47: one line in the reservation of **build roots** (`maximumPhaseMegabytes ?? Infinity`), nothing for services or levelling.
- **All servers on m02, m06 and m08 were started today** (ages in `grants.json` under 6 hours), so after that landing. Age does not explain it.
- The admitted amounts 323, 405 and 938 are what each machine has **learned**: `residentServiceReservationV1` takes the measured peak of earlier servers, at most the 1,024 of the table (`dev mcp stdio`). That is why they differ between machines and are equal on one.
- **`memory.serving` (512 MB kept) does not fit m08.** It would charge at least 512 MB; m08 books about 303 (use + 22). The "surplus" of about 660 is the unlevelled reservation, 938 − 270.
- Why m08's holders do not level stays inferred (native gate or an older checkout; its tools are marked as behind). `promoted.json` gives the digest of the promoted tools, not the text a running server holds.
