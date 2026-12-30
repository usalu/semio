# Codebase table trees

Packages and compile-health observations follow repository paths. A package that owns a branch keeps its row visible when the branch is collapsed. Goals follow goal identifiers. Tickets group by goal or date, builds and timings group by worker and project, artifacts group by scope and worker, and blockers group by area when one is available.

Branches start expanded and remember manual changes across reloads. Filters reveal matches through their ancestors and carry their own temporary fold state. Sorting uses matching records to rank branches and their siblings. Pages repeat ancestor rows for context and count visible records and collapsed branches.

The Codebase tree scenario runner uses jsdom to exercise the dashboard scripts and Lodash to check the expected order. It verifies reload persistence, filtered matches, page boundaries, keyboard folding, and focus retention during live refresh.
