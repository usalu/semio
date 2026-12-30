# XLSX hyperlink projection owner

The bounded worksheet hyperlink projection now has its own Cargo owner under `🧬️schema/💡️inferences/🔗️hyperlink`. It depends on snapshot-model, vocabulary, XML and ZIP; model reexports it at the original inference path. The source body is unchanged apart from its imports. The model dependency is one-way, avoiding the number-format cycle.

The shared `xlsx-app-source-boundary` contract includes both owners and resolves limits with the exact Cargo unit identity. The test checks the model’s registered 4,608 active-line limit and uses SQLite to independently check the measured counts against the resolved limits. Execution was queued for host capacity.
