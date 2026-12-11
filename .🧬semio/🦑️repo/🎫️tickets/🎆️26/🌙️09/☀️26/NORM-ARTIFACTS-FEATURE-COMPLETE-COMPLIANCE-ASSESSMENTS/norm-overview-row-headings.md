# Norm overview row headings

The shared trace renderer now uses the normative clause, the localized coverage status and a bounded excerpt of the authored description as each row heading. Individual trace IDs remain stable as addressable row keys. Long details retain the full clause, recorded ID, entity, implementation detail and description in their existing child rows. Reference tables outside the trace use their existing column layout.

The production Rust heading logic was compiled and compared with an independent SQLite UTF-8 byte budget and word-boundary calculation for 1,948 combinations across the 974 current rows and both locales. The full labels stayed within the UI limit. The browser test now inspects the actual heading in the first row of each section and checks that the long EN 1991 rail clause E2.20 exposes both its heading and full authored description. The browser source suite and its focused TypeScript check passed. The hosted cases require a running Play origin.
