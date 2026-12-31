# Retained site source staging

The local-site candidate passed an issued artifact roster, owner and scratch directory that the current publisher ignored. Publication now admits the owned artifact, checks its exact roster and physical snapshot, copies each file into the absolute issued scratch root while checking the copied digest, and rechecks the source after copying. Incomplete scope, mismatched roster or owner, relative scratch, and overlapping build/scratch directories are refused. General publication without a retained source continues to use its existing staged-copy path.

The new integration test first reproduced staging outside scratch, then passed with the issued root and all refusal cases. parse5 and JSDOM independently agreed on published document links. The complete site suite passed 47 tests, including the real Flow publication case. The publication and candidate sources typechecked with zero errors. The preexisting site test file itself still has eight unrelated graph-fixture type errors. A test asset path was shortened while retaining its registered asset directory and file behavior so the suite stays under the workspace path limit.

## Graph fixture follow-up

The eight graph-fixture type errors were reproduced and cleared. The test now obtains a real admitted catalog build contribution and validates unknown graph output fields before using them. Its existing target and negative coverage is preserved. The complete site suite passed all 47 tests again, and the publication, candidate and test roots typechecked with zero errors.
