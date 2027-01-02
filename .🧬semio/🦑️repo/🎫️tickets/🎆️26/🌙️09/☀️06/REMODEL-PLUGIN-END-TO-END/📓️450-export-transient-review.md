# 450 export transient review

450 reports six E0609 references in the export panel to export_unit, export_up and export_texture; live source likewise has all six references and the live RemodelingTransient has none of those fields. This comparison uses the compiler diagnostics for frozen 450 rather than independently locating its snapshot file.

A further three missing-field references occur in retained-commands/🦀️.rs:442–444, which sets these options. Add the three String fields to the transient struct and its transient_root! fields list together. Derived empty defaults are understood by the panel as auto, auto and original. Existing Remodel struct literals found by search use struct update. The action bridge, manifest and retained command route already refer to setExportOption. No additional concrete compile blocker was established in this narrow source review. No build was run.
