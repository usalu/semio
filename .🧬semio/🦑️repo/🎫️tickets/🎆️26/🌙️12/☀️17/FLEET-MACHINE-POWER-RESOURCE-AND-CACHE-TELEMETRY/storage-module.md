# Storage module

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/💽️storage/`.
Mesh change: `meshCollectV1` accepts `imagePorts.only` (category names) so one category can be collected.
Fleet data: only `partitions.json` per origin carries sizes; the census categories (`disk.json`) are not published.
Unused plugin dependencies: not provable; dependency generations are keyed by lock content of an owner, so only unheld generations are cleared.
Live dry runs: see `🗑️generated/plan-*.json`, `storage-live.json`, `fleet-live.json`.
