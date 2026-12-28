# NativeReceive path-default preflight

No additional concrete authored stdio or Shooting field/helper risk was found in the live source inspected. The scan isolated `NativeReceive` structs/enums, excluded tests and macros, and found 26 stdio path-default attributes (10 PDF and 16 glTF) and five remaining Shooting scalar/array path defaults. Their helpers are `const fn` and their authored field spellings satisfy the derive's primitive or fixed primitive-array limit. Four STEP defaults on other structs were excluded because those structs do not derive `NativeReceive`.

Evidence: `20261228T140631117Z-25155-rzt6uw`, `20261228T140641941Z-25539-skyvji`, `20261228T140649099Z-25770-6f3xs5`, and `20261228T140739274Z-27188-s9gsmd`. The scan is static and cannot establish the result of the active recapture compile. No production source edits or builds were made.
