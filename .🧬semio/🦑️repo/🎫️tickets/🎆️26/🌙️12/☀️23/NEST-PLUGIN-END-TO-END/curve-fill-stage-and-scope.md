# Curve Fill stage and sheet-rule scope

The dedicated `fill-curve` tool now labels stage 2 “Curve ready” / “Kurve bereit”. This tool is identified separately from the ordinary Nest and sheet-fill tools, and its builder refuses a missing Curve target; the existing linear job already reports stage 2 only when its Curve placement result is done. Sheet stage definitions and indices are unchanged. This stage label does not change run lifecycle or claim that a resident job has terminated.

In Curve mode the Rules inspector now explains in English and German that seed, work limit, search lanes and sheet options apply to Sheets. The fields remain editable for later sheet work. The linear engine is a deterministic one-pass placement algorithm over the authored curve, elements and gap; this pass does not introduce ineffective seed/lanes/quality controls or a new algorithm.

The shared EN/DE JSON fixtures and focused extracted Rust/SQLite probes passed for the dedicated Curve Fill label, its job stage mapping, unchanged sheet compression, and mode-specific guidance. Existing localized solver-choice cases also passed. The 2D WASI source-closure preflight read 16 crates with zero refusals. Native typechecking and mounted behavior were not run.

Ordinary `nest` remains a shared immutable Sheet/Curve tool definition, so its completed Curve result still maps to the sheet-labelled compression stage. Adding a sixth shared stage changes the sheet stage denominator; choosing a separate tool only at start fails direct toolbar starts or a mode change during a resident run. A complete fix needs a mode-aware progress/definition contract that follows rebinds while retaining sheet stage counts, or an equivalently authenticated mode transition. No global framework API was added here.
