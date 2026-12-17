# Graph overlay serialization error

Installer `20261216T174839746Z-60580-hsiowb` reached graph producer and failed E0277 because `task_overlay` tried to propagate a JSON serialization error directly into its own `Error`, which accepts `io::Error`. The affected call now converts the original serializer error through `io::Error`, matching the neighboring manifest serialization helpers and preserving its cause. No overlay or custody behavior changed.

The changed source parsed in `20261216T175717200Z-75944-41bvh0`; managed native compilation remains pending.
