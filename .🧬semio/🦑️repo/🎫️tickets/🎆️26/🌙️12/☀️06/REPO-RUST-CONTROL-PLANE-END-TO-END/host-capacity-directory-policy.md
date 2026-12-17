# Host capacity policy matches directory storage

The live Repo build loader rejected the checked-in host-capacity policy because its removed `attaches.maximum` setting was still present. The closed policy schema permits no additional properties. A live-schema inventory found only `attaches` outside its declared keys and no missing required keys. A search of the process and Repo source found no remaining host-capacity policy consumer of that property. The Rust Cargo store's identically named test counter measures a different behavior.

The authored policy now omits that one field. Settings for memory, swap, pressure, load, file descriptors, waits and job sizing retain their authored values. The test corpus validates the live policy and rejects reintroducing the removed property. Both Repo's parser and Ajv validate the same neutral cases.

| Evidence | Run |
| --- | --- |
| Red test, published policy rejected with `/attaches is not allowed` | `20261217T004253734Z-27808-p9rspi` |
| Guarded update, checked against current live schema and unchanged surrounding JSON | `20261217T004305984Z-27995-e8oh85` |
| Green focused check, 2 tests and 4 assertions, live loader no longer refuses | `20261217T004311151Z-28061-gg8e1w` |
| Official test-file route | `20261217T004338809Z-28631-v6e91q` |
| Next retained release source capture | `20261217T004357637Z-29226-7eqjbz` |

The official run passed two tests and four assertions at checkout `c0a2635c7224` under its registered `build-host-capacity` suite. Four source inputs changed afterward, including the host-capacity schema, so its result is specific to that snapshot.
