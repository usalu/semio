# Lowpoly example reuse audit

The editor registers the gallery as document examples. Choosing an example switches the document; it does not insert that example into an existing document. The Lowpoly catalogue panel currently offers only primitive creation.

The existing clipboard paste implementation creates fresh object and group IDs, rekeys managed mesh child handles, retains nested groups, checks the object limit, emits one mutation batch and selects arrivals. This supplies the correct semantic core for insertion after converting an example snapshot to a clipboard fragment.

A direct catalogue insertion route needs a schema-defined command and typed dispatch, manifest and catalogue bindings, retained-job classification, and tests for repeated insertion and group/mesh identity. The editor crate already depends on the examples crate; implementing the lookup there avoids a reverse commands-to-examples dependency. The gallery lookup should return an authored snapshot and include the Forest source as well as the composed examples.

Opening an example, selecting its objects, copying and pasting into another Lowpoly document is the existing user-accessible reuse path.
