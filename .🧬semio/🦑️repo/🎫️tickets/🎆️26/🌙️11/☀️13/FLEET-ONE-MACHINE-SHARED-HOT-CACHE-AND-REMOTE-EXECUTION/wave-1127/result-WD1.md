# WD1: warden kills within-grant subjects under foreign memory pressure

Stage `WD3a` (`/Users/ueli/semio-wave-sp/1207/WD1/a`, queue head; the ids WD1a and WD2a belong to older stages). Red proof `WD3a0` (`.../1207/WD1/a0`): 5 of 11 tests fail on the unfixed law.

## Cause
The memory safety law (`🪓️memory-safety`) counts compressed plus swapped memory whoever owns it. With fseventsd at 23 GB, the swap and backing ceilings fire while our own compressed memory is 0.9 GB. The rule `suspended-compressed` then ends every subject suspended past `memorySuspendBriefSeconds` (20 s), within its grant or not. Ending them frees almost nothing.

## Fix (decision table)
| host state | within grant | over grant or ungranted | rule in log |
|---|---|---|---|
| ours (resident + owned compressed) at least 30 percent of compressed + swap | old law | old law | old triggers |
| foreign-dominated, not emergency | spared, suspended ones resume, suspends and base cancels dropped | cancelled, largest overage first | `foreign-pressure` (level hold), `over-grant` (each cancel) |
| foreign-dominated, emergency | cancelled after the over-grant ones | cancelled first | `emergency` (within grant), `over-grant` |

Admissions stay held (hold true) so new work is throttled. Policy values (schema `Policy.const`): `memoryForeignDominatedBasisPoints` 3000, `memoryEmergencySwapFullBasisPoints` 9500. Emergency = kernel pressure critical, or swap used at least 95 percent of swap files plus growable swap volume. Texts en + de at guard and danger. Oracle: `🧪️tests/🪓️memory-safety/🐍️.py`, 5 new cases, the 35 old expectations unchanged. No Rust twin exists for this law.

## Proof
`repo stage test` of the memory-safety tests, protected, grant-shelter, out-of-memory replay and `🧪️tests/🟦️.ts`: 105 pass, 0 fail. Precheck OK.

## Live mitigation without code (coordinator decides)
- No policy file or env knob: the policy is a schema constant. The only live control is `~/Library/Caches/semio/host-capacity/warden/mode` (`observe` or `enforce`). `observe` stops all kills and suspends but also all protection; not changed by WD1.
- The root cause is fseventsd. Restarting it needs root (reboot is certain; `sudo launchctl kickstart -k system/com.apple.fseventsd` may be refused by SIP). Fewer watched directories and event bursts slow its regrowth.
- Until the fix lands: run fewer parallel land batches; a within-grant subject suspended longer than 20 s under high swap is the one that dies.
- The warden code is loaded by `repo` at start, so a landed fix takes effect after the warden restarts (the warden restarts itself when its code digest changes).
