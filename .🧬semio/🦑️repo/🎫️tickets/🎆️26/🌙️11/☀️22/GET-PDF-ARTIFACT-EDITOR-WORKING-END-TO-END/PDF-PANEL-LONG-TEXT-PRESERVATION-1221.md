# PDF panel fields preserve over-budget source text

27 December 2026, 12:21 UTC.

The PDF panel input helper now requires the original value to fit exactly before creating a blur-commit editor. The three callers are bookmark title, attachment description, and figure alternative text. Each caller provides an English/German explanation. The over-budget row is display-only and includes a clipped preview in its description. This path does not construct an edit control or register a commit binding. Attachment add/download/remove and bookmark navigation/organization stay available.

Six language-neutral byte-boundary vectors passed in Node. The mounted source guard test failed before the change and passed after it. An independent pypdf/PyMuPDF comparison read exact bookmark titles and Figure Alt strings, including the suffix beyond the 512-byte UI limit, in six controlled files. The existing eight attachment vectors still pass under the common input guard. Pinned Rust parsed the mounted panel source.

Long values still need a complete long-text input path. Focused-edit ownership across concurrent changes remains separate. Current-source native panel and browser Save/reopen have not executed.
