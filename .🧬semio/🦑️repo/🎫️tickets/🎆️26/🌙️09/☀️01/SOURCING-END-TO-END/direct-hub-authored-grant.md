# Direct Hub Authored Grant

The root direct Hub birth now reads an optional SEMIO_SCRIPT_CAPABILITIES grant through readBuildAuthoringCapabilitiesV1 before issuing a fresh original. It requires the exact request, workspace, code root, selected tool, declared launch, and release mode; the existing authoring schema caps child elapsed time at 86,400,000 ms. The unprovided case keeps the 14,400,000 ms policy default. Received process envelopes take precedence and do not enter fresh birth.

For the requested launch the argv supplied to the validator is ["dev", "hub", "http://127.0.0.1:8789", "--packages", "stdio,stdio-text,gis,sourcing,space"]. The authored arguments and selection are ["repo", ...argv], and launches contains that exact array. The implementation uses the selected build tool (nx by default) and release profile.

Both the managed target and direct registry load DevLocalHubScript. That owner selects packages, preflights descriptors, uses source snapshots, materializes the trusted catalog, and validates and publishes the candidate before serving.

The Hub test suite passed all 5 tests and 59 assertions via repo tools exec --light bun; the language-neutral child-limit fixture is checked independently by Ajv and the production validator. The first run reproduced the missing override before implementation.
