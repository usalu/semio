# Shared Reply Slot Design

The staged patch exposes the existing close-ticket reply storage without changing close operations or treating pending custody as idle. The accessor rejects any resident invocation, grant, work, original-loan marker, or selected body; it permits an existing reply only for the external owner to validate and resume. The retained-clone accessor additionally rejects a seated retirement owner. Existing emptiness and drop checks still require the external owner to drain the reply. The names distinguish an idle dispatcher from a necessarily empty reply, though callers must not infer that the returned slot is empty.

The patch includes a focused test for repeat borrowing and refusal of partial dispatcher metadata. It has passed patch dry-run against the current tree; compilation and runtime validation remain pending coordinated integration. Staged output is `🗑️generated/shared-reply-slots.patch`.
