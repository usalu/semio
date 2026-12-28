# Plugin tag admission

The combined component release reached source admission and stopped before compiling because the manifest exported `validPluginTags` from a module that did not implement it. The descriptor admission path uses that export to reject malformed plugin tag lists.

Added the missing validator using the authored `PluginTags` schema and the existing framework schema compiler. It rejects over-limit arrays before checking their items. Added language-neutral cases and compared the validator with Ajv for normal records, duplicates, malformed tags, and the length and count boundaries. All five plugin tag tests passed.

The descriptor admission module and the repository release command both imported successfully after the fix. The regular one-job GIS and Stdio release is queued again.
