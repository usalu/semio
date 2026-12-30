# 🚦️ Our memory gate at "warn": a proposal (29 December, 12:05; no stage)

## What happens today
- The gate takes the worst of five signs. On the hub four of them say "normal": 7.6 GB are available, 23 % of the memory, and below 15 % would be "warn". Only the fifth, macOS's own level, says "warn" (`kern.memorystatus_vm_pressure_level` = 2).
- At "warn" everything waits except requests in the lane for small needs (up to 1,024 MB each, 2,048 MB in all), and that lane has been nearly full.
- macOS says "warn" because of what is ALREADY compressed: 24 GB of two system services that nobody uses at the moment. It says nothing about whether new work still fits.
- Measured at 12:03: not one page swapped out within 20 seconds.
So the rule holds back work that would fit, for hours, and nothing we do ends it.

## Proposal
When ONLY macOS's level says "warn" and our own four signs say "normal", let a request pass if all of this holds:
1. it needs at most 2,048 MB;
2. it fits by our own count: available, less floor (4,096), less what was promised and not yet used;
3. **nothing is being swapped out:** under 1 MB/s over the last 60 seconds. This is the condition that matters; the sign of real distress is movement, not what is lying there;
4. compressed and swapped memory together stay below 80 % of the memory, the existing "critical" line (now about 62 %);
5. one at a time: the next one only when the last has run 60 seconds and condition 3 still holds.
At "critical" nothing passes, as today. The watchdog stays as it is.

## The danger
- New work can push memory of others out; then the machine starts swapping although every number was fine a minute before. Condition 5 is for that: one step, look, next step. On 6 December the hub crashed at 138 % compressed and swapped memory; condition 4 stops at 80 %.
- If one of the two services comes to life, its compressed pages come back into memory at once. Nobody can rule that out. The floor of 4 GB is what is left for it.
- It is a remedy for a sick machine. The cure is the restart; with it "warn" goes away and the rule is never used.

## Where, and how to prove it
`softHostReasonV1` in `📏️decision/🟦️.ts` and its Rust twin; the sample must say WHICH sign gave the "warn" (today only the result is kept). The numbers belong into the policy, off by default for everybody but the hub at first. Proof: replay the hub's recorded samples of 6 and 29 December against the old and the new rule: how many more would have passed today, and none on 6 December.
The installed programs decide by their own Rust text, so requests of `repo cargo` keep the old rule until the next program. That limits the gain now: only what goes through the TypeScript gate would benefit.

**My recommendation:** not today. The restart of `fseventsd` helps sooner and more. Build it afterwards as a normal stage, because the two services grow again.
