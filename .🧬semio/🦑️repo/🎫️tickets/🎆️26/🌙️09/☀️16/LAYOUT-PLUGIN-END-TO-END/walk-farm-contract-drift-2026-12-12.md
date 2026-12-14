# Walk Farm Captured Contract Drift

Run 20261212T091313894Z-82542-k7pxiz failed bundle reference b727848e on missing WALK_FARM_CHILD_MODULES_V1 and WALK_FARM_CHILD_VARIABLE_V1 exports. The live captured launch implements a different protocol: WALK_FARM_ROOT_VARIABLE_V1 and WALK_FARM_MODULE_NAME_VARIABLE_V1, and its captured child entry explicitly refuses every named deriver because the registry does not exist. Its co-located tests assert that behavior.

The live child module imports the missing exports and expects a single SEMIO_WALK_FARM_CHILD JSON payload with root and a nullable registered module. The owner-discovery farm passes moduleName owner-deriver for its specific deriver, and a different existing test expects that registry, payload and successful launch. Its fixture additionally expects an unnamed module to fall back to live files; the current farm instead explicitly refuses that case. These two test suites express contradictory authority contracts, not only missing symbols. Restoring placeholder exports or switching launch formats alone would either bypass the explicit captured-source refusal or leave children unable to open their intended deriver. The owner deriver exists at graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs, but its captured-generation inclusion and intended authority require proof before registration.

The focused existing graph-protocol test was run before changes and failed on the missing export, confirming the bundle defect. No implementation was changed and no heavy rebuild was run.

## Resolution

The authorizer schema ComputedImportSites declares the owner-discovery farm deriver as a root of the walk child. The captured loader checks the snapshot digest and admits only resolution targets backed by captured images. The captured launch now passes one closed JSON selection; its registry has a literal import of that declared deriver, and the child dispatcher rejects unknown names and extra fields. Where the caller supplies a module path with a captured launch, it must be exactly the registered path under the workspace root; an unnamed or foreign path is refused. No live-file fallback was introduced. The declaration now matches the validator argument.

Both graph-protocol suites passed (four tests total), including foreign and unnamed path refusals and captured launch cleanup. Local repo typecheck passed for four files, including one importer, with no affected errors or declaration drift; it reported six diagnostics elsewhere. No native build retry was run.
