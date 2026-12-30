# Active Details selection guard

The active Sourcing editor Details producer renders the viewer Details tree and then adds editor-specific property, attachment and photo controls. Its prior first-row and first-matching-photo choices could expose editing controls for an arbitrary member of a plural selection. The editor-specific row controls now require one selected row, and the photo caption, camera and removal controls require one selected image belonging to that row. The viewer Details tree and its existing first-row presentation are unchanged.

The actual mounted render_details path has a new native test driven by a language-neutral seven-case fixture in English and German. It covers empty, singleton, multiple, duplicate and foreign selections and checks editor/photo control presence and the localized caption label. Ajv validation and an independent fast-json-patch comparison passed for all seven cases and two locales. Native compile and execution were not run in this pass.

The typed UI schema still has no sanctioned capture-specific target declaration and renderer authorization seam for this active control. No capture metadata or executable generic action was added, and the opaque selected-photo hash was not reversed or treated as authority.
