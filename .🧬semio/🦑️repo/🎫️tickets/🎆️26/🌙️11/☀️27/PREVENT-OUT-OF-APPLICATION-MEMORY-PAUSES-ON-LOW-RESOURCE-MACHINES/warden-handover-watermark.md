# Warden Handover and Watermark Initialization

The main entry awaits dynamic disk-watermark imports, dispatcher publication and controller construction before it invokes the warden loop. The successor sends its private ready acknowledgement inside the loop, after it has seen the predecessor's lock. Watermark startup can therefore delay the acknowledgement; the observed timeout alone does not establish which pre-acknowledgement step caused the delay.

The loop first calls the watermark's synchronous tick after acquiring its lock and adopting orphaned suspensions. A lightweight lazy adapter can start initialization on that first tick without blocking memory sampling. It must retain the most recent mode and memory hold, contain initialization failures, and forward to the real controller when ready. Stop must mark the adapter stopped without waiting indefinitely for unresolved imports, retire a controller that arrives late exactly once, and check cancellation after imports and before publishing the dispatcher. Handover awaits stop before releasing the predecessor's lock.

A fake deferred initializer can verify acknowledgement and lock ordering, continued ticks while initialization is pending, latest hold propagation, rejection containment and stop-before-resolution behavior. This audit changed no runtime source or process.
