# BIM through the tray, Lighting system and first Space

The private paid IFC4 editor now advances Kitchen → both light fixtures → table → WC → cable tray → Lighting system → the first Space. The WC supplies its source-bound family, body, product, absence of overrides and storey to the tray. Both lighting occurrences and the tray type authenticate the Lighting system. The first Space retains its measured quantity, profile, body, product, seal and inventory. The private fixture follows the same sequence and checks its issued row IDs under a 64-work grant. The Rust fixture has yet to run.

- The light fixtures are #2266 and #2274, sharing type #2258. Both captured meshes contain 16 vertices and 24 triangles. The second fixture's drop override is 0.7 m. IfcOpenShell run `20261213T181521189Z-39682-gxm8gb`.
- The table #2290 and WC #2307 match their captured family, geometry and override state in both retained IFC exports. The table has a width and depth override, and there is no WC component override. IfcOpenShell run `20261213T181648800Z-40036-dejd7e`.
- The Living Lighting Tray #2315 is type #2318, Tray 100x50, in Ground Floor. Lighting system #2319 assigns the tray and both light products and relates to their building. Roof Space #2328 has the expected placement and extrusion. The vector and oracle passed against both retained exports in `20261213T182439002Z-41909-ect2rx`.
- Source composition and Rust syntax checks passed across 605 overlay inputs and 609 ordered applications. Run `20261213T182341291Z-41642-d7mdl3`. Canonical SHA-256 `892a1554f86b09337b3478eb932c2c967db0c386acbcfb8cfcb7b13e16540437`. Build inventory SHA-256 `0fa37fe2740bd5d16e365ee4fd04c58e9f51786e28dd8fc798fcf1dcc3aab6f4`.
- Reusable later-Space row and selected geometry owners are independently staged. The first Space inventory is a prefix. It still needs the remaining split, curved and same-storey geometry proofs before it can authenticate all twelve Spaces. Zone, Area Scheme and Grid owners have independent source and retained-capture receipts and await that complete inventory.

The guarded Deflate-related compiler retry remains in the queue, inner run `20261213T181144661Z-38562-1j3v11`. A process sample at 18:24 UTC recorded `fseventsd` at 3,857 MiB RSS and 100% CPU, and a separate repo process at 1,784 MiB RSS. Earlier broker data showed crowded active swap. This observes current users of memory. It does not identify the originating filesystem workload or prove the cause of the earlier Claude Code pause. One guarded compiler request remains, with the broker's reserve intact.

The local tool used its sealed fallback after the live build code imported a missing symbol. This retired worker left all live product files untouched. The registered Stdio decoder migration and fresh, full native and hosted acceptance remain open.

Guarded build receipt `507696649da7f669d317d1469ec85de1c2fac3267b2aa9ad811c3b6b14ee806a` binds both live toolchain inputs.
