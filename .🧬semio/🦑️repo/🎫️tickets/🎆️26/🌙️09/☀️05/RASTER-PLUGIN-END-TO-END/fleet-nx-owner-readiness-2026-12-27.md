# Fleet Nx owner readiness

The reported `g1-m21` degraded partition state was not independently rechecked: `repo fleet why-not-ready g1-m21 --language=en` returned “The fleet store could not be read.” No worker state was changed.

The repository cache-store owner at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts:303` describes its supported stale-charge healing: an unheld receipt whose quote disagrees with capacity can be requoted under exclusive custody; a held charge, busy image, or removal-only opening is left unchanged. That comment does not establish that the reported failed retirement evidence is a stale-charge case or that a fleet verb can safely trigger recovery on this worker.

No authorized live-worker reset, detach or destructive recovery route was identified from the available evidence. The exact missing retirement evidence and prior owner failure need inspection through the worker's owner diagnostics before a safe recovery can be recommended.
