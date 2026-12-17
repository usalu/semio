# Draw Component Route Check

The component is `semio-hub-draw-component`; its entry point exports `semio_hub_draw::plugin::plugin` and `DrawApps`. Its Cargo playground declaration selects `s.draw.drawing@1/*#editor`, variant `draw`, and React port 6064. The authored guest scenarios require both editor and viewer to reach idle against the produced component and descriptor.

The supported browser command is `repo dev playground draw react prototype`. A `repo show projects` query failed because the sealed graph reader was refused admission. A separate component target was cancelled to avoid competing with the active playground staging; capacity reported negative memory headroom. The Draw route test was submitted via `repo test-file` but remained queued under memory admission and was cancelled to avoid competing with staging. No execution result is claimed.
