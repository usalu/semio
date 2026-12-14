# IFC4 borrowed shared entity view

The private model view borrows either a contiguous IfcEntity or an issued paged row, exposes id and simple/complex structure, and lends one component or argument per paid access. It does not create a copy or transfer ownership. Manifest: af857e11da5cc13ffc52730404490cfe207efa6ca5ad1f2249b2f49c2fbb90db; fixture successor: 72a1b0156d1c9422ad412a9c1ab6c71bd449f7e2078adf006a66d49aa0e3d6b7.

SQLite indexed complex replay successor afb35ef1fc061ae9a8f6f530129ae2d94aa6907a53d143291fb521db0f9575dc checks the view against the issued primary and two ordered components and avoids a temporary-reference fixture expression. Rustfmt passed, but native Rust compilation and execution were not run. The independent verify-ifc4-sqlite-complex-order.py oracle checks the SQL component ordering separately.

The registered snapshot still owns IfcEntity values with contiguous arguments; this view is a reader foundation and does not migrate ownership, serializers, the schema, the indexed collection or the registered decoder.
