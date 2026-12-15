# History Panel Retry Audit

The panel requests a snapshot only when its history tab changes from closed to open. A focused-program change while that tab remains open does not trigger a new request. The snapshot refresh silently catches read failures and has no retry; closing and reopening the tab triggers another request. A successful response is suppressed if a newer history patch was already applied to the same owner. This is a source-level finding, not a browser reproduction.

The open-panel owner tracker now requests a snapshot on initial open and each actual plugin/instance change, and resets on close. Stable re-renders of the same owner do not request again. The existing per-owner history-order fence remains unchanged. A focused Bun regression passed all eight open, close, equivalent-owner and owner-change assertions; transient read rejection still has no automatic retry.
