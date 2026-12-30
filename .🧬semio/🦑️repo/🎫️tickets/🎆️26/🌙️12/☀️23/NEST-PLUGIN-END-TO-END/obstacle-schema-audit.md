# Obstacle wire representations

Added the change-obstacle kind to the Nest3D text grammar, aggregate mutation JSON schema and TypeScript union, added the leaf payload schema and component descriptor (binary tag 22), and added ordered obstacle patches to the sparse diff JSON schema and TypeScript surface. Required payload fields are containerId and obstacleId; expected, replacement and before are optional. The obstacle patch requires id; replacement and before are optional.

Validation: the grammar keywords match the 23 Rust KINDS in order. `repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/obstacle-schema-check.mjs` passed Ajv checks for valid add/delete/change mutations and a sparse diff, and refused missing required keys. Rust codec and wider generated schema checks are owned by the coordinator.

## GraphQL and protobuf facets

Added `Nest3dChangeObstacle` to the mutation GraphQL union and protobuf oneof (new tag 23), using the existing snapshot `Obstacle` type. Added `Nest3dObstaclePatch` and the optional obstacle patch list to the container diff facets (protobuf tag 7); optional before and replacement fields retain presence. The package split files were not changed.

`repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/obstacle-facets-check.mjs` passed: the independent GraphQL parser checked the type and union fields; protobufjs parsed and resolved snapshot, mutation and diff descriptors and checked all new field tags and types.
