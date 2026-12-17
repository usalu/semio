# Policy Import Recheck

The current authored root build policy and the live `BUILD_HOST_CAPACITY_POLICY_V1` import both contain no `attaches` property. The sole remaining authored `attaches` key in that file belongs to fleet reason weights, not host capacity. The reported failure was logged during an earlier import; the specific captured policy bytes responsible are not established by that log.

Replaying the exact two live imports in the build door now fails earlier in `storage/🍎️image/⚖️availability/🟦️.ts`, which reads removed `ImageProtocol.const.reclaim.availability`. Its importers include the cache budget opening refresh and image reclaim modules. The current directory-only backend needs those obsolete integrations removed by their owners. No closed schema or unrelated reason labels were changed.
