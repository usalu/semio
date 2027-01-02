# Browser acceptance for image pattern fills

The dedicated Pages journey imports a two-colour PNG through the Draw canvas drop path, waits for the image to paint, and opens Pattern for a selected rectangle. It reads the image actually delivered to the inspector. A Sharp pixel check requires an opaque blue sample on the left and an opaque gold sample on the right, with the expected preview dimensions. The journey then activates the localized fill action with Enter and checks the exported pattern, undo and redo. The input image comes from the language-neutral fixture and is generated with the browser test suite's independent canvas library.

The pixel check passed and rejected both blank and swapped thumbnails in `20270101T051211414Z-63798-x56hvs`. The journey passed the Node syntax check (`20270101T051240789Z-88982-p1p786`). All five Python runner tests passed (`20270101T051313229Z-16687-kdb92v`), including exact release pins and both language invocations.

The separately managed pattern browser run `20270101T051317584Z-20178-ofafvc` waits for canonical staging, verifies and serves the production candidate, then runs the journey in English and German. The full in-app journey and native tests have no passing result yet. [Pattern inspector and native checks](draw-pattern-picker-inspector-jan01.md)
