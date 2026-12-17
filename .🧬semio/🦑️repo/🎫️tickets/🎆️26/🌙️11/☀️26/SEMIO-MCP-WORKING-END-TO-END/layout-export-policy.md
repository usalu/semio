# Layout Export Policy Findings

The configured catalog audit reports `UnmarkedUserPathWrite` for `exportIdml`, `exportPackage`, `exportPdf`, `exportPng`, `exportStep`, and `exportSvg`. These are false positives from the export verb: the command argument bridge decodes page IDs for PNG, SVG, PDF and STEP, and no arguments for IDML and package. None accepts a caller-selected filesystem path.

The retained export job completes with `ArtifactDownloadOutput`, carrying chunks and a filename generated from the page ID or document name with sanitized characters and a format-derived suffix. This is download metadata, not a filesystem write by the command. The audit should distinguish download output from caller-selected path writes; marking these commands destructive or as user-path writes would misrepresent their behavior.

Evidence: layout editor `🔀️args-bridge/🦀️.rs`, `📤️export-tool-job/🧵️retained/🦀️.rs`, and `📤️export-tool-job/🧾️metadata/🟦️.ts`. No authored policy change is justified for these six findings.
