# Board snapshot recovery

Native board sync now returns a descriptive error before caching a refused snapshot, retains the previously accepted host and registry snapshot, retries future syncs and logs once per rejection episode. Its valid/invalid/corrected neutral fixture and Rust recovery test are authored but not compiled or run. The native attach path has no visible user-facing diagnostic channel in this change.

Browser snapshot sync returns before changing selection or camera on refusal, retains the existing canvas, and exposes a localized English/German alert that clears on a later accepted snapshot. The actual sync helper test passed (20261231T171034204Z-43512-mgsy0x); changed browser source parsed successfully (20261231T171124403Z-52361-fce2mv).

BoardSnapshot accepts edge labels, but the live board descriptor conversion discards them and EdgeDescriptor/EdgeData have no text field. Rendering edge labels would require a wider engine contract change.
