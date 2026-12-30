# Fleet status closed refusal and CAS policy compatibility

Read-only source comparison based on the coordinator’s already-observed fleet-status sources result. No further remote read, fleet operation, setup or mutation was performed. The observed message names $.machines[0].refusals[0].cause as outside the decoder enum but does not include that cause’s value; it remains unknown.

## Exact refusal path

🚢️fleet-status/📥️readers/🟦️.ts:188–191 calls readRemoteExecutionFleetFactsV1. 🌐️remote-execution/🚢️status/🟦️.ts:42–64 requests the scheduler’s /v1/fleet/load and calls requireRemoteExecutionShapeV1("FleetLoad", table, ...) before adapting any machine rows. The validator at 🌐️remote-execution/🟦️.ts:61–65 uses the local 🏃️execution/🧬️schema/🌐️remote-execution.json. FleetLoad:2389 onward refers to LoadRow; LoadRow:2167 onward checks its refusals array at 2273 through definitions.Refusal at 2455. Validation failure prevents that reader from producing the fleet fact; collectFleetFactsV1 records the failed source and error at 🚢️fleet-status/📥️readers/🟦️.ts:592–619. The outer FleetFact refusal summary accepts strings, but cannot repair a rejected scheduler load.

The current authored Refusal enum is memory, swap, swap-activity, pressure-critical, pressure-warn, files, attaches, load, queue-order, ramp, quiet-limit, occupied, slots, disk, not-ready, draining, warden-cancelled, replica-behind, implementation-behind and input-differs. The ServerPolicy refusalScopes schema requires the same 20 keys, and current build policy explicitly sets attaches to worker (20261228T175558225Z-44070-h98z4c and 20261228T175636876Z-45167-i2la2u).

One independently verified local drift exists: the handwritten RemoteExecutionRefusalV1 union at 🌐️remote-execution/🟦️.ts:31–32 omits attaches while the schema and policy include it. This is type/schema misalignment. It does NOT explain the observed enum failure if the live decoder really used this exact current schema, because this schema accepts attaches. The actual sanitized cause and the exact code/schema generation serving and decoding the observed request were not disclosed, so neither version skew, malicious input nor a new legitimate cause can be diagnosed from the error alone.

The producer’s current scheduler takes result.refusal into cooldown accounting at 🌐️remote-execution/🗓️scheduler/🟦️.ts:654; 🧊️cooldown/🟦️.ts:35–44,80–84 counts those causes. Scheduler refusalRows at 796–797 emits the counted keys and fleetLoad at 799–810 attaches them per machine and in the aggregate. This is a closed producer/consumer contract, not authority to replace arbitrary values with a guess.

## CAS and generation boundaries

The supplied observation also reports CAS policy difference, without its exact field or producer/consumer generations. The current local CAS policy comes from 🗄️cas/🧬️schema/🔣️.json definitions.Policy.const, materialized by 🟦️.ts:18–20; requireCasPolicyV1 checks semantic watermarks and bounds at 29–38. The fleet CAS reader imports that local policy and combines it with local hint/census and partition data at 🚢️fleet-status/📥️readers/🟦️.ts:466–472. No conclusion about which CAS field differs, whether remote policy is stale, or which component owns a repair follows from those source reads. Generation null is a separate reported source condition; this audit does not equate it with or derive it from the refusal/CAS mismatch.

## Safe owner route

First obtain the already-authorized owner’s sanitized exact cause and the authenticated producer/consumer code and schema identity from existing receipts, without publishing private machine data or blindly probing. Compare that cause to the producer’s actual declared enum and scope policy, and separately identify the exact CAS path and authenticated policy identities. If it is a legitimately authored cause absent from one side, change the shared schema, handwritten type, producer scope and all consumers together through their owner; add a schema-first fixture with that exact cause in per-machine refusals, aggregate refusals and cooldowns, verify closed rejection of an unknown cause, and add an independent validator parity test. If the running sealed decoder is merely stale, publish/activate the correct coherent owner generation through its normal custody and verify the existing status route. Do not blanket-widen the enum, coerce unknown values, mutate scheduler counters or relax CAS enforcement. A local type fix for attaches is separately justified by the current source, but is not claimed to fix the observed incident.

## Source preimages

SHA-256 observations in receipt 20261228T175622120Z-44714-mxjz2n, relative to 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/:
- 🏃️execution/🧬️schema/🌐️remote-execution.json a8e04d942f0064aecb2be9b7b2bce8ebf5bdd0667f627e574a1c54506f736037
- 🌐️remote-execution/🟦️.ts 56305f64e87981e881227d476ce7fd3ab2a00548ec0f0542e71bf11e84589368
- 🌐️remote-execution/🗓️scheduler/🟦️.ts e670ac484609ba7e543f6eb44165e6e6c202f7cc07f142ec90b108862beb25ce
- 🌐️remote-execution/🗓️scheduler/🧊️cooldown/🟦️.ts 9007e5e590ecac38233ef37104a47fee94e9589bf5e5d40a2d63d5798b84baba
- 🌐️remote-execution/🚢️status/🟦️.ts ae7de5e6470f6531f8ca1460fc4d3cdba9eccf89d4bab093cb60b6362b0ca00b
- 🚢️fleet-status/📥️readers/🟦️.ts 733c9b37b29b4822388a2ba09d02bea2d16c8dbf7a734fcaecceaae9e16b8447
- 🗄️cas/🧬️schema/🔣️.json ca30840a308434c6bc4761c3a2dde353d6a22b7224d3a55bb8ad2eb336cdee4c
- 🗄️cas/🧬️schema/🟦️.ts d5fdca2963fd7017cfc31dbd47de53a27f2039ea2ac5e76185c9850c80b2cdfd
