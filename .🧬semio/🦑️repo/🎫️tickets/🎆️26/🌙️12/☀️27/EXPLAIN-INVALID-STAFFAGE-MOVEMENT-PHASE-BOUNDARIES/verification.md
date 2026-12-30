# Movement phase boundary validation

A phase boundary must stay between 0.01 and 0.99 and cannot share another phase's start. The inspector explains the specific problem in English and German and links the visible message to its input. An invalid edit stays visible after blur and leaves the persisted scene unchanged. Escape restores the stored number, and valid edits continue to update the shared composition.

The browser regression first failed against the earlier Pages package because the duplicate field had no invalid state. The live implementation passed in Chromium at 320 CSS pixels and WebKit at 1,440 CSS pixels. Both exercised duplicate detection, localized range feedback, blur, Escape, correction, and persistence after reload. The input compares the same normalized hundredth as the scene authoring helper.

Both browser probes passed again against the staged Pages package.

The React TypeScript check and all 67 focused composition, tab, timeline and active chrome tests passed.
