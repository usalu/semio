# Sourcing startup download ownership

The component boot worker reports progress on each downloaded core. It now reuses one BroadcastChannel for the response and releases the original reader on successful completion, a read failure, or cancellation. The progress cadence and response bytes, status, and headers are preserved.

The neutral fixture reproduced three failures against the original implementation. The focused three cases passed with the Node BroadcastChannel and lodash byte-count reference. Twenty-five existing boot-progress and streaming core payload tests passed under Vitest. The bounded slice size, gzip detection, and memory-grant streaming were left in their existing owners.
