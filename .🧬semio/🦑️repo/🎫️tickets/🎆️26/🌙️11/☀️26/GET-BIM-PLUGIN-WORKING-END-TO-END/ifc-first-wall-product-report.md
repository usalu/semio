# First IFC wall product

Private `ifc-first-wall-product` normalized updates SHA-256 `2429161c63cceb7d862cf135d42804d0d6d06f9220999c84bcb56b152b5988ef`, based on `zhz-house-bcf-first-wall-shape-carrier`, adds a writer-private product donor and a source trait projection for authored wall key and name. It does not alter the editor or carrier.

The original writer revalidates the typed placement, axis and complete shape through the same-writer shape owner before every product turn. The donor incrementally hashes the exact `IFCWALL:` key, copies GUID, label, tag and `.STANDARD.` text under grants, builds the canonical Part-21 argument vector and appends the product immediately after the retained definition. The returned receipt is the actual writer row ID; replay rechecks its source values, placement and definition. It has not yet been connected to the carrier, containment, type, material or quantity owners.

Staged tests cover one-item donor construction and denial, UTF-8 label, canonical product fields, and the historical House GUID `2KtFbRRhmYWnqDkc3aATMJ`. Three staged Rust files passed tree-sitter syntax parsing. No Rust build or test was run, and no source-backed product commit or retirement fixture has yet executed. The historical House vectors in `ifc-house-first-wall-vectors.json` were checked independently in the ticket's earlier IfcOpenShell work.
