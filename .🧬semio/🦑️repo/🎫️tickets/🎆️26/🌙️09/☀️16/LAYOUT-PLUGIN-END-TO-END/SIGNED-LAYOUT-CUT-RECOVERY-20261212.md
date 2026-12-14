# Signed Layout Cut Recovery and Picker Placement

The retained cut `2ee5a60a4289` reached the real release component compiler. Its first compiler error was E0599 in Stdio contract assembly because the frozen assembly still calls `ArtifactExecutableIdentity::named`. Current source instead receives the executable identity explicitly. That immutable run could not stage the component. Its owned shell stopped with exit 130 after the error was confirmed in the exact cut and in the active compiler log. The attempt log remains at `🗑️generated/layout-signed-resume-overlay-20261212.log`.

A fresh signed run is live at handle `98433` with cut `d3dd7fd6cffadfe73a14189df6043bdb6692088598bd98bcb8d3a6a92bc78054`. Its current log is `🗑️generated/layout-signed-fresh-integrated-20261212.log`. It includes the current executable identity constructor. Neither signed browser scenario has run on this cut.

The signed browser fixture on the shared worktree now opens the real file chooser on one Blueprint page, switches to a second page before supplying the file, waits for the new frame, and checks that the current page does not paint the picked image. It switches back to verify source colors on the original issue page. The exported Package must identify that same page before the original's exact bytes, link and Hub receipt are accepted. The pointer scenario reuses the same page creation and selection helpers.

The updated modules passed Node syntax checks. The independent ZIP check accepted the correct issuing page and refused the same frame and source bytes packaged on another page in `20261212T172222116Z-92696-w5a2ae`. Inspecting the fresh frozen cut confirmed that the strengthened browser fixture was authored after its capture. The signed journey on that cut is baseline coverage. The new page-switch journey still requires a subsequent applicable browser run.

The three native shared Canvas2d wire and ownership tests passed in `20261212T171939512Z-91018-8y0ggo`, including the conditional readiness case. This does not verify live typed GPU publication.
