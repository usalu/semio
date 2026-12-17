# Fleet power verification

## Live rollout on 16 December 2026

The [initial inventory](inventory.md) lists seven Semio-advertised devices, five four-channel Gen 4 power strips and two single-channel Gen 3 Plug M units. The inventory predates the cloud change. No other advertised device was commissioned. The local-only commissioning run disabled Shelly Cloud on these seven and reread the configuration and live connection state. All seven reported disabled and disconnected. Before and after outlet states agreed on every channel. No relay command was sent.

The group store at `/Users/Shared/semio-store/v1/fleet/power` holds the pinned inventory, current readings and event logs. The designated observers are g1-server, g1-m12 and g1-m15. The replica supervisor started worker observers. The server used a temporary read-only observer while its running supervisor still had the previous topology. The temporary observer exits when a fresh supervised server heartbeat appears. The server's earlier standalone lease test exited after its lease expired as intended.

All three observers independently reported 22 fresh readings in one check. Fifteen outlets were on and seven were off. A later check showed transient missing readings on two observers. The monitor flags unavailable data and withholds recovery. A further verification must confirm the new code has been adopted by each supervisor after rollout. No claim is made that every host is running it.

## Why control remains inhibited

* Outlet names disagree with the roster. Strip 02 channel 3 names Mac 08 and was off while the apparent host reported activity. Strip 03 channel 1 and strip 05 channel 1 both name Mac 10. Two channels have no name. The fleet origin suffix is not the physical machine suffix.
* No observed device had local authentication. Each reported initial state off and disabled auto-on. Local credential files and verified bindings have not been issued. Enabling authentication without an agreed means of retaining and distributing credentials could lock out other operators. Changing restoration behavior on an unverified outlet could energize intentionally disconnected equipment.
* Local verification found AC recovery enabled on the Mac Studio. Several member reports did not establish it. The startup check supports noninteractive setup on eligible AC-only desktop Macs. A running process is not proof of an unattended boot, disk unlock, LAN permissions or worker readiness. No live AC interruption has been attempted.
* Calibration is advisory. With twelve paired minutes, excluding the server made the Mac Studio outlet appear to belong to g1-m08. Including the server changed the leading match to g1-server. The implementation includes server load and excludes the store server from automatic cycling. Correlation is insufficient to identify a physical lead.
* A fleet-wide reservation inhibits a second attempt after an ambiguous result. An unavailable shared store deliberately prevents recovery. The future console path is signaled by an escalation state. IP KVM hardware has not been installed or tested.

## Validation scope

The test suite includes local HTTP simulations, language-neutral fixtures, independent Python checks, a race between two controllers, missing workload or boot evidence, maintenance during authentication, an ambiguous acknowledgement, controller restart, missing service readiness and successful verified recovery. Live tests only read the relays. No Windows, Linux or devcontainer host was rebooted. The repository graph initially failed on the missing CAS mount, so validation used the authorized native fallback alongside the repo script interface. The type check also exposed incorrect host-capacity policy typing and Windows pointer arguments. Those were corrected. Windows native FFI behavior remains untested on this Mac.

The [operations guide](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🔋️power/README.md) documents commands, controls and failure handling. The implementation uses the vendor's [local RPC authentication](https://shelly-api-docs.shelly.cloud/gen2/General/Authentication/), [switch](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Switch/) and [cloud configuration](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Cloud/) interfaces. The Mac check distinguishes restart after AC loss from the separate [power connection setting](https://support.apple.com/en-gb/125517).

## Rollout check at 21:40 CET

The final local runs passed 151 Node tests and 26 Bun tests, plus the independent Python checks and topology oracle. Strict TypeScript on the sidecar, command and controller tests returned no diagnostics. The grouped read test used the real devices and returned all 22 channels. The updated server observer produced a local calibration report using CPU evidence from 16 origins. Seven candidates, one ambiguous outlet, three weak matches and eleven insufficient samples were recorded. No candidate authorized a switch. The server and both worker observers then each showed all 22 readings fresh. The worker snapshots prove live monitoring but do not prove that the latest grouped polling and AC setup code has been adopted on each machine.

The ticket remains open. Turning on automatic control requires verified wiring, protected controller credentials and AC startup proof. The actual return to fleet service after a hardware power cycle remains unverified. No controller is armed.

## Recovery reservation audit at 21:43 CET

I reproduced two failures. A hold during device authentication and a failed relay preflight each left the fleet locked before any power command had been sent. I moved the exclusive reservation to the final write callback and added a second check of the target heartbeat, observer votes, maintenance markers and time window. A cancellation inside this callback archives the reservation before transmission. An ambiguous transport result retains it. The tests now check the presence or absence of the reservation as well as counting actual write attempts.

The rerun passed 28 Bun and 151 Node tests. The independent oracles passed and the strict TypeScript check reported no diagnostics. The live audit again found 22 fresh readings per observer, all seven cloud connections disabled, and zero armed channels. The local supervisor still has the earlier topology. Reloading it would affect shared services. The temporary server observer continues until a fresh supervised heartbeat appears.

The roster and outlet metadata checks found no independent host serial or asset binding. The worker heartbeats that were visible did not attest AC restart. The authority file was absent on the server. No relay was operated and no credentials were changed.

## Commissioning blocker recheck at 21:43 CET

Three consecutive goal turns reached the same commissioning boundary. The latest status command showed zero bound targets on each observer and 22 fresh readings on each. All seven devices still reported authentication disabled and cloud disconnected. The duplicate Mac 10 label and two unnamed channels remain. The local calibration had six candidates across 22 outlets, compared with seven earlier. That change reinforces why a ranking cannot authorize a power cut. No current member heartbeat verified AC recovery. The server still uses the temporary read-only observer.

The outstanding evidence is a verified outlet-to-origin inventory, locally protected credentials for the authorized controllers, and unattended startup and service recovery proof for the target machines. No available digital inventory ties the power leads to the machines. Energizing a disconnected outlet or interrupting an unidentified load to infer its identity could interrupt another machine or defeat planned maintenance. No live cycle was attempted. The ticket stays open for commissioning.
