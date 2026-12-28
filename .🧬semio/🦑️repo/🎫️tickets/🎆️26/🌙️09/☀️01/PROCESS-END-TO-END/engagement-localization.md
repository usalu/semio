# Engagement command localization

The workpiece command hint was English in every locale and its parser accepted only English commands. The German hint now names `zurück`, `vorwärts`, and `alle`; the parser accepts these and the German utility labels `Schnitt`, `Bohrung`, and `Anbau` as well as their English counterparts. Parsing remains case-insensitive and continues to use the first word.

The shared JSON cases cover both languages, whitespace, case, and unknown input. Rust tests consume the cases and check the rendered English and German hints. The targeted repository test was requested; the repository runner reported a sealed-entry promotion in flight and machine memory contention, so its completion must be checked before claiming a pass. A third-party behavioral oracle is not applicable to this application-specific vocabulary; `serde_json` independently reads the shared fixture.
