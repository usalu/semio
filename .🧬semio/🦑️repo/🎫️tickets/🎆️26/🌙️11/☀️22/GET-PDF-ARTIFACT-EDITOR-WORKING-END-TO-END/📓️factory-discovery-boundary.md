# Factory Discovery Boundary

The ordinary Cargo workspace scanner admits component manifests with a component package and plugin or extension component-kind; deployment-directory is not required. The neutral host fixture under plugin/host/testing/component is an actual tagged standalone Cargo component without deployment-directory. Retained and component-stage tests also construct that shape. A global deployment-directory filter would change that contract.

Prefer subtracting exact physical shard manifest paths declared by factory owners from ordinary discovery, then admitting those paths only through exact held or retained factory roster expansion. Avoid plugin-ID deduplication: owner and shards deliberately share component identity. A root-wide inventory scan was interrupted due to load, so this is not an exhaustive enumeration.
