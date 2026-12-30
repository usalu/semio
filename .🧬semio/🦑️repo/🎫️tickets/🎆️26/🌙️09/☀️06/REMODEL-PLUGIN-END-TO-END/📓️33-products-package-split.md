# Products and outbox package

The session product preparation and retained outbox now belong to the production session-products package and depend on the session-contract package. Frame notes are transferred through the product constructor. The outbox exposes its lifecycle and current publication kind; its storage remains private. Existing mesh-publication and point-reduction tests remain with their implementation.

Offline Cargo metadata accepted the product manifest and both included fixture paths exist. The queried session and product closures have no over-limit rows: the session test closure is near at 3,862 of 4,000 active lines and 228,288 of 262,144 source bytes. No Rust compilation or test execution was performed. Shared lock refresh is being coordinated separately.
