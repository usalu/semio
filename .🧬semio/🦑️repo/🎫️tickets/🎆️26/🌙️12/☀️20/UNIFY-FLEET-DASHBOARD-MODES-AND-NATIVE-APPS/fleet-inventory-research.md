# Fleet Inventory Research

The worker-status fixture at `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️machines.json` contains example origins g1-server, g1-m02, g1-m05 and g1-m09, and example bindings of g1-server and g1-m05 to two Shelly Plug M Gen3 devices; an unbound Power Strip 4 Gen4 channel is also shown. This is a test fixture, not evidence of live current topology or telemetry. Its status and watt readings must not be presented as live.

The power module README identifies `v1/fleet/power/inventory.json` in the mounted group store as the authoritative provisioned inventory; local private credentials are separate and were not read. The Shelly commissioning README identifies Plug M Gen3 channel 0 and Power Strip 4 Gen4 channels 0–3. The worker-status fixture models observations, bindings, machine resources, and unknown/unbound outlets separately. No network scans or device requests were performed.

## Mounted Store Inspection

At inspection the mounted inventory contains 23 outlets across 8 devices and 3 configured observers. Three observer snapshot files each contain 23 outlet entries. The mesh roster contained approximately 22–23 non-metadata entries during inspection and is changing live. The inventory outlets do not contain machine origins.

The repository worker-status `🔌️power/🔣️plugs.json` contains 16 machine-to-outlet mappings; all 16 device/channel pairs match the mounted inventory. Twelve include correlation evidence, so these should be presented as inferred rather than physically verified. The remaining seven inventory outlets have no mapping in that file. Join on device identity and channel, and show unknown/unmapped outlets and snapshot freshness explicitly. The roster supplies fleet membership; the inventory supplies outlet topology; observer snapshots supply measurements; the mapping file supplies associations with their evidence. Counts are point-in-time and must not be hardcoded.
