# Surface result export row ownership

The BEM Results export built a temporary vector of typed surface rows, then copied each authored name into the table. The indexed run export and the full results export now pass an ordered iterator to the same table builder. The builder moves each name into its text cell. The editor calls the builder only after choosing CSV or XLSX, so an unsupported format never reads the row source.

The shared fixture covers order, commas, quotes, Unicode and all six columns. SQLite agreed with the fixture in `20270101T130748660Z-93414-ja25oc` and the mounted Rust sources parsed. The original source failed the new ownership witness in `20270101T130721873Z-92871-h1xjst`. The two actual test-inclusive packages passed source admission in `20270101T130748660Z-93413-tyfrbj`. The native law checks the original name allocation and row order. Existing native CSV and XLSX tests cover the published table output, including an independent CSV reader. They remain unrun on this release cut.

The change removes the intermediate vector and name copy. The active final serializers still run synchronously. A cancellable paged Results producer remains a separate runtime requirement. [Run and Results progress audit](run-results-progress-recheck-20270101.md)
