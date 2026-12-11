# WGPU Asset Stream Ownership

After fetch returns, an unread response body can escape on stale continuation, invalid Content-Length, exhausted reserve attempts, or reader acquisition failure. HTTP status rejection already cancels its body. Once a BYOB reader is acquired, exceptional read, validation, or continuation exits release the lock without cancelling the unfinished stream. A retry can then reset the renderer's partial response while the old network body remains active.

The proper sequence is to distinguish natural EOF from exceptional exit, request and settle cancellation of an unfinished reader, and release its lock in a finally path. Before acquisition, cancel the body on every post-fetch early exit. Preserve the primary failure if cleanup refuses, and do not start a retry while previous response ownership remains unsettled.

The 16 MiB encoded response limit matches `concatenateReferenceImageSource`'s 16 MiB encoded chunk limit. The decoder's 64 MiB source capacity is divided by four for its source pixel count limit; it is a decoded-image pixel budget, not an inconsistent encoded transport allowance.
