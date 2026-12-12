# Reviewed stage to browser publication provenance

The successor publication probe now has an opt-in `--reviewed-stage pw` check. Its fixed reviewed contract pins the `pw` descriptor SHA-256 `2e5bd71cb058b97cef505e058b81dd435157fc13d47872d0aee04463a651814a` and patch SHA-256 `e91e43479acde69109c8e89352426bb0cbc4424433bdd396edb32d0515a64bb9`, explicitly classifies all 25 stage write paths, and refuses unknown stages or paths. Under the existing owned source-cut hold, it verifies the 25 actual postimages plus the House fixture input, requires each of 16 explicitly classified runtime Rust postimages to be a unique matching WASI compiler input, and checks the unique component artifact. Stage-control reads are bounded. Tests and manifests are checked as held bytes, not claimed as executed compiler inputs. A selected stage reports only source/provenance compatibility: it does not prove producer tests, a corrected mounted implementation, a publisher ACK/lease, a durable continuing hold, or browser acceptance.

The validator and stage contract table are parameterized; only explicitly reviewed stage names and their pinned descriptor, patch and complete path classification are accepted. The source must be a held checkout containing the staged postimages; a stage overlay itself is not automatically a checkout authority. The compiler-input check requires unique matching WASI unit records, not an independently proven transitive dependency graph from the final component.

Red `20261211T013942167Z-39946-phs9ro`; stage, source custody and acceptance-runner tests passed 29 tests in `20261211T014140438Z-41673-jujrfl` with neutral vectors, Ajv and SQLite. An actual held 5f47 source and preserved compiler receipt were correctly refused against pw postimages in `20261211T014050458Z-40969-3orz29`. A corrected matching Wasm and actual positive stage-bound publication do not yet exist as observed evidence. No compile, publisher, or browser ran.

## q0 update

The successor contract table now also pins reviewed q0 descriptor `4ebbcba2fb418edbad8000b9107b4eb54eca26d40a42471d8ccb6a1f17eaacbc` and patch `23f9a81fadfbf6280e0f435cd42322fe774f8ea7f1d0e13f484681f448b87107`. It explicitly classifies 27 stage writes: 17 runtime Rust files, eight test files and two Cargo files, plus the House fixture input. The added wall-layout production file and unit test are separately classified. Both pw and q0 descriptor/patch integrity and classification cases passed in `20261211T014233719Z-42387-iqp0fz` (29 tests). Actual historical 5f47 was correctly refused against q0 postimages in `20261211T014248133Z-42577-aczfip`. A real q0-held source, compiled component and authenticated publication remain unobserved.

## SHA-256

- `bim-stage-binding.mjs`: `406f9305de64c24631b65b687d9cc1a99ddf7b518641ac9e9e536a742897ad4c`
- `bim-stage-binding.test.mjs`: `34f9ccf6e62c3571ef27fc3d7cfe91a2ad3478b1cdac25763e729b8592d9cb9a`
- `bim-stage-binding.vectors.json`: `17070bbfe5dfbe255fabda08c9d988da892b89d832ad8f3a45595b19978509fc`
- `bim-stage-binding.schema.json`: `43ee19216b124e3078ee398307d943f88791243c851b803215712c85f0f4358f`
- `bim-successor-publication.mjs`: `b8a9e24b38f97827f95a1af86d589d1732a66b8d13958d02ccdb35ce59582493`
