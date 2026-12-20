# WFC Tick Rebaseline Audit

The browser observed two production E0063 errors in WFC2D/WFC3D preview decoders. Additional old test-only payload literals are present in WFC2D preview unit line 90 and WFC3D fill unit line 211, preview unit line 201, and editor unit lines 494 and 552. These test-only constructors omit the new fields and default; the browser compile diagnostics do not cover them. Concurrent edits may shift these lines.

WFC3D viewer preview line 50 calls the editor instances_delta_json with three arguments while the reverted editor signature at line 300 takes two; the prior delta repair restores the intended three-argument signature. This mismatch was not among the two observed E0063 diagnostics. Bitmap output still applies the decided mask and Grid3D preview still uses decided_assignments. No builds or source edits were performed.
