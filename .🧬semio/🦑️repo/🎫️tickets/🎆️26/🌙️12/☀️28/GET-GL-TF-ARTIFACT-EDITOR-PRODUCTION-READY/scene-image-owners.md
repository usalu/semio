# Scene image owner isolation

Scene image publications and ImageView resolution now use the exact active LocalDocumentOwner object supplied by Interpreter. Windows sharing that owner share publications; a distinct owner, including a new owner with the same identity, cannot see them. Publications are independently leased, conflicts are ambiguous only within one owner, and changing or withdrawing the last matching publication revokes stale object URLs. Retirement revokes every held URL and notifies subscribers immediately.

A missing or retired owner cannot publish or resolve the scene-image scheme. This includes standalone/non-document scene mounts without an owner; ordinary image URLs remain unchanged. Such mounts need an explicitly supplied document owner if they intend to use scene-image names.

Verification: direct Bun registry suite 6 passed, 29 assertions, covering same-owner publication leases, two owners, equal identity with distinct objects, conflicts, fresh URLs, retirement and invalid data against the DOM. Ticket-local Vitest mounted production publication, ImageView and context, with two owners, same-owner windows, missing owner, an ordinary URL and retirement: 1 passed. All changed source paths fit 256 characters.
