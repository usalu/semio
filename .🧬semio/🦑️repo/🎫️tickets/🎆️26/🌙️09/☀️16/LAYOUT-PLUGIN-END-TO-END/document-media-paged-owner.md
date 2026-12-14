# Document Media Paged Owner

Editor run `20261212T101624971Z-47800-rbry77` found that the paged parent constructor did not accept the requested current-document requirement. The sole caller already hands off a verified memberless folder archive; its existing downstream hydration checks the parent requirement. The loader now accepts that verified owner, moves its original pages into the retained parent, keeps an empty member archive, and enables the current-document identity check. The parent stores the requirement used by hydration. No archive bytes are copied or retirement bypassed.

Focused `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --locked -p semio-plugin-document-media --lib` passed (exit 0; run `20261212T101849156Z-48875-2wxjv5`) with existing warnings. The downstream instance crate was not included in this check.
