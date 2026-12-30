# Current component preview and utility scope tests

The focused World3d sweep found three stale checks: two component tests called the retired synchronous preview API and the indexed-normal test's neutral fixture entry was missing from the shared tree. The preview tests now use the same staged sample helper as their neighboring tests. The indexed-normal input was recovered exactly from the local committed fixture. The original expected coordinates, geometry isolation, authored normals and bounds assertions were kept.

Seven renderer files passed 37 tests and 1,790 assertions (`20261229T142318675Z-8710-d16pkb`). Separately, the two real ShellHost utility-scope tests passed with Vitest and DOM support (`20261229T142318677Z-8712-3eix25`). These checks exercise active component sample handling and browser scope logic. Whole-editor release and current packaged interaction results are separate.
