# Original Socket Integration Audit

## Confirmed compile failure

- 🌎️hub/🏗️bootstrap/🔌️document-socket/🧱️types/🦀️.rs, project_server_frame (lines 340–365): the exhaustive ServerFrame match omits OriginalOpened, OriginalPage, OriginalClosed, OriginalMissing, OriginalProgress and OriginalError. These carry no frontier and must be included in the no-projection arm.

## Authority race to resolve

- 🌎️hub/🏗️bootstrap/📌️check-in/🦀️.rs, SessionOriginalSource::read_page (lines 458–463), revalidates the frontier after reading but releases the resulting document gates on return. 🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/🦀️.rs queues the page, and the socket loop (lines 763–766) holds only live socket authority while sending it. A write can advance the document after revalidation and before delivery; confirm and enforce the intended exact-frontier linearization point.

## Scope and verification

Read-only source audit of the Hub socket integration and protocol matches outside Store sync. No Rust build was run because the host is disk constrained. No production files were edited.
