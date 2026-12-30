# Attachment description clipping

The editable attachment panel used a display-only `UiText::clipped` as the input value. A description above the 512-byte UI value limit was displayed with an ellipsis and could be committed back as that shortened value on focus/blur, silently removing its suffix. The panel now creates a text editor only when `UiText::try_from_str` admits the complete description. Otherwise it keeps the display preview and shows an English/German explanation that editing is unavailable there. Add, download and remove remain available; read-only reader and descriptions that fit retain their existing behavior.

## Actual route

`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs` builds the attachment description input with `commit("blur")` and binds `attachment/describe`. `🧭️navigation/🦀️.rs::describe_attachment` clones the addressed file and replaces its description with the committed string in a SetEmbeddedFile mutation. The WGPU focus dispatcher `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧭️event-model-and-focus/🦀️.rs` commits the current buffer on blur; the React lazy Input `🧰️framework/🔨️modules/🖱️ui/🧱️elements/✏️Input/🟦️.tsx` also commits on blur. These are source traces, not a live UI run.

## Evidence

`attachment-description-oracle.py` creates controlled PDFs with a 605-byte Unicode description and its 511-byte clipped value, plus binary attachment bytes. pypdf and PyMuPDF independently read the exact long description and data and observe that the clipped variant loses the tail. It does not execute this product. Eight language-neutral ASCII/multibyte byte-boundary vectors pass the ticket Node check; source predicates cover the admission branch and preserved attachment controls. An extracted actual `UiText::try_from_str` implementation and native vector assertions typecheck with pinned Rust `--test -Zno-codegen`. The two changed product Rust files parse. A native panel-tree regression covers short, exactly 512-byte, over-limit UTF-8, both locales, reader mode, download and remove; it has not executed. No browser, native build or product Save/reopen was run.

## Limits

This guard addresses a long description already present when the panel renders; it does not establish revision ownership for a focused short draft whose underlying description changes concurrently. That requires an authoritative expected-value/revision binding and a stale-edit refusal. Editing descriptions above the fixed UI limit needs a separate complete typed draft/chunked value path; this guard does not provide it. The preview is clipped and the full source description remains in the PDF, but the panel does not display all of it. Exact names above the UI argument limit are a separate issue.
