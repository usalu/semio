# Historical Digests in Git Objects

A read-only streaming `git cat-file --batch` scan of the 7,762 loose objects enumerated at the start completed with no matching SHA-256 digests and no missing objects. It disabled optional locks, lazy fetch and replacement objects. Concurrently created or removed objects are outside that fixed enumeration, and packed objects were not included.

The repository has two small packs (about 18 MB and 51 MB) and two large packs (about 8.5 GB and 9.2 GB). A separate bounded-memory scan of the small pack indexes and their objects was submitted; it is running as command session 94181 and should be polled rather than repeated. Pack file modification times alone do not prove when every contained object was created.

The small-pack scan completed exit 0: 18,809 distinct objects from the two pack indexes were read, with no matches and no missing objects. This does not cover the two large packs or objects that appeared after enumeration. No Git data was modified.

A streaming all-object scan of local Git blobs was started through the capacity gate using `🧪️all-object-audit.py`. It emits progress and can be cancelled; session 45692 must be polled. It reads reachable and unreachable objects available to Git, disables optional locks, replacement objects and lazy fetch, and writes no Git data. It had processed 190,000 blobs without a match at the first observation. This is a point-in-time scan and is not complete.

The all-object scan completed exit 0. Git enumerated 1,295,742 available blob objects; the streaming reader hashed 82,260,778,860 uncompressed bytes and found no matches for the 18 digests. The scan included reachable and unreachable objects Git could enumerate at the time, including packs, with lazy fetch and replacement objects disabled. It cannot cover missing or unavailable objects, objects added after enumeration, other machines or semantically equivalent content. No Git data was modified.

The local `.cache/f/observed` directory contained 678 object-shaped files. All decompressed as valid Git object records; none was a blob, none exceeded the per-object limit and no read error occurred. This directory therefore supplied no missing blob content in that observation.

The local closure-content and closure-graph metadata were inventoried at roughly 2.1 GB. A read-only, progress-reporting search for the 18 digests in their JSON files was submitted as session 34286 through the capacity gate. A metadata reference, if found, will not by itself prove the content remains retrievable.
