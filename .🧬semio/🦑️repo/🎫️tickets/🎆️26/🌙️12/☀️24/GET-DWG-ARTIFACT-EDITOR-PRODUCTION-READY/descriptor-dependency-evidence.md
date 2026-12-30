# Stdio descriptor dependency failure

Release run 20261227T120039326Z-44858-c03icq, output.log lines 8248–8253, reports: `semio-plugin-describe describe: refusing to write a placeholder descriptor ... plugin assembly failed — s.stdio.md has unresolved dependency s.stdio.txt`. The descriptor process compiled and executed the linked Stdio component; this is independent of the DWG editor Rust compiler errors.

The main Stdio plugin assembled binary, md, epw and idf. Artifact schemas declare md → txt, epw → txt, txt → binary, and idf → no dependencies. TXT runtime is hosted by stdio-text, so it must enter the main roster as definition-only, with no native codecs. The composition generator now computes the transitive closure from the artifact-owned schema dependencies, emits hosted definitions, and lists their packages in the main Cargo dependencies. The generated main plugin and manifest are updated accordingly.

The existing prepared guest versus full authoring descriptor Rust test invokes the plugin and provides integrated coverage. The neutral runtime-host test now verifies the transitive roster, Cargo dependencies, and hosted runtime separation; it passed with 4 tests and 334 assertions via repo tools exec --light bun. The fresh release is the integrated runtime validation; no duplicate compilation was started.

The modified generator module was imported and read all 38 artifact schemas successfully; the local dependency chains above were observed from its actual parsed inputs.

## Prepared catalog follow-up

The newer authored assembly supersedes the earlier explicit definition-only roster: it passes the prepared definitions to `ContributionRegistry::beside_prepared`, which checks local dependency identities against that set. The actual generated compressed catalog contains the TXT definition. The neutral regression independently inflates that catalog, checks the entire local dependency closure and confirms hosted contributions remain external. Run 20261227T135708354Z-44754-87myw0 passed 4 tests and 346 assertions. The Rust prepared-roster test also compares prepared definitions to all authoring assemblies; the release provides integrated validation.
