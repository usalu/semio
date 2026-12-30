# Wgpu linked-read adapter

Four real wgpu bridge modules imported a missing sibling 🔗️linked-read/🟦️.ts. Their call sites require an instance-scoped linked-read dispatcher; the existing PluginRuntime singleton owns the actual linked-read server, registered artifact sources, cancellation, deadline and completion contract. This was an absent adapter rather than an alternate import path.

The new wgpu adapter binds each globally unique admitted instance to its plugin's existing linked-read server, routes only link-resolve effects to that owner, refuses duplicate ownership, and removes/cancels requests on retirement. The existing createApp/destroyApp lifecycle already calls admit/retire. Nonlinked and unowned effects continue to their existing handlers.

The focused test first failed on the missing module. The final run 20261226T175033657Z-57774-1g97zs passed 16 tests and 54 assertions across the adapter and existing shared server suite. It checks the actual four importing source files and Bun resolution, the shared language-neutral link fixture with AJV, routing, duplicate request suppression, owner separation and retirement. This does not constitute a release build, full TypeScript typecheck, or end-to-end live Flow check; the existing release session was not duplicated.
