# Editable Layout from the native Tender editor

The native **Export tender copy** command offers editable Layout in English or German. Both options appear on all twelve registered editors. The command publishes the current Tender model and verifies the embedded Tendering source against that model before offering the download. The existing native download size cap applies.

The Rust layout implementation emits editable text stories, totals and threaded frames on A4 pages. The language and the canonical Tendering source are included in Layout data fields. Invitation output retains the invitation marker and excludes prices. A fresh publication represents the current tender model. Original format attachments and vendor-specific formatting need the source file.

All fourteen standalone Rust Tendering tests passed. The independent [Layout check](verify-native-layout.mjs) opened the Rust output with the Layout parser and reopened it through Tender. It exercised English and German priced examples, an invitation, and a mixed-VAT estimate with an optional position. For each of those four files it checked exact story IDs and text against the TypeScript publisher and verified that an edited Layout quantity changed the matching position. Each sample has three pages. The standalone Rust suite also tested a description spanning multiple pages.

The registered descriptor JSON and Pack were updated together using [the descriptor update](refresh-layout-options.mjs). Both decode to the same descriptor and the existing Pack encoded identically before the edit. The nine site, catalog and admission tests passed. A Rust test exercises the editor command and download effect, but the Hub component suite and mounted browser command remain unrun on this machine.

The original integrated browser build is still live in graph planning and has reported zero capacity above the machine floor for its request. The Pages checkout therefore still contains the prior standalone build. Direct native PDF export and a Layout import command inside the native Tender editor are outside this change. The existing TypeScript application can reopen edited Layout files.
