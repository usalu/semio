# Replicated icon source lifetime

The mounted icon renderer used a convenience load that released its byte-file source as soon as the object URL was ready. It also checked the icon abort signal only after the underlying source read finished. With two icon requests for the same replicated payload, canceling one request left that request waiting for the other request’s read.

The IconRenderHost request now leases the real byte-file source through the render result, including failures. Cancellation while awaiting bytes immediately releases only that request and rejects with its original reason. Another holder keeps the shared read alive. Once ready, the render consumes the same verified object URL and holds its lease through renderer progress and completion. Ordinary HTTP and asset transport still use the same schema and pixel budget.

The neutral fixture uses the actual byte-source owner and mounted request port, with an independent noble BLAKE3 address and a controlled icon renderer. It reproduced the pending cancellation before the change. The repaired case passed nine assertions, including exact payload, sibling ownership and release after render. It does not render real GPU output or place a retention limit on completed page URLs.
