# Model generation custody fixture refresh

Preflight `20261229T214241030Z-83417-s2cw95` exercised removed model-publication callback plumbing. The live coordinator now retains separate native support collectors per pinned publication, keeps the final collector, and supplies the frozen root to describe. The current model owner holds each selected component model and validates the frozen source, authored JSON/Pack bytes and model rechecks before and after the consumer.

The refreshed test runs the real serial publication planner and real support publication/collector scopes: two genuine support generations are published, the final scope is live and points at the last bytes, and prior and final scopes are invalid after settlement. Its extracted production model owner test holds two test models and checks the final model as well as the first, with SQLite outcome oracle for positive, last JSON mismatch, last Pack mismatch, last source mismatch and post-consumer source change. The latter uses controlled ports and is not a physical frozen-lane integration. The coordinator source wiring is checked separately. No production source changed.

Focused run `20261229T214511381Z-10357-vqtqfc`: 3 passed, 48 assertions. No compiler or browser was run; full publication and physical model custody remain separate integration gates.
