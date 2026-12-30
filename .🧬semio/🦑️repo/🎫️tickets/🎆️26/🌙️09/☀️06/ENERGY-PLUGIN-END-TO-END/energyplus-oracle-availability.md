# EnergyPlus 25.2 oracle availability

The [official 25.2.0 release](https://github.com/NatLabRockies/EnergyPlus/releases/tag/v25.2.0) lists macOS ARM and Ubuntu 22.04/24.04 as supported. Its [published assets](https://github.com/NatLabRockies/EnergyPlus/releases/expanded_assets/v25.2.0) include the following prebuilt archives (sizes as displayed by GitHub):

| Platform | Archive | Size | SHA-256 |
| --- | --- | --- | --- |
| macOS 13 arm64 | `EnergyPlus-25.2.0-cf7368216c-Darwin-macOS13-arm64.tar.gz` | 199 MB | `e7976e82509d961bcf484963a1a7109db4cae318dfc318898f97183f4097deda` |
| Ubuntu 22.04 arm64 | `EnergyPlus-25.2.0-cf7368216c-Linux-Ubuntu22.04-arm64.tar.gz` | 220 MB | `b5247538b4ecbaec9ea57754b55d5d8cd3e07059b3c485db387b5430a8fa1f5a` |
| Ubuntu 22.04 x86_64 | `EnergyPlus-25.2.0-cf7368216c-Linux-Ubuntu22.04-x86_64.tar.gz` | 229 MB | `e454fecd0f40be2e7ad8b574722b58ef8b9adc15aadfa31716f1c70a93ced4da` |
| Ubuntu 24.04 arm64 | `EnergyPlus-25.2.0-cf7368216c-Linux-Ubuntu24.04-arm64.tar.gz` | 219 MB | `6efbc94b94584c55835f7f972752cf5e92717ae2fee36dcc17bdb533dd92c909` |
| Ubuntu 24.04 x86_64 | `EnergyPlus-25.2.0-cf7368216c-Linux-Ubuntu24.04-x86_64.tar.gz` | 228 MB | `4641bc1cb4fd94267eb0e66d8b84a3a2ecc6735fa8d5007206df265508e15f85` |

The release also offers a 152 MB macOS arm64 DMG and Ubuntu `.run` and `.sh` installers. No asset was downloaded or executed in this check.

The repository already registers a **test-only** oracle, not a general `repo tools` EnergyPlus entry. `✏️s/🔌️plugins/🔋️energy/🔮️oracles/🛠️toolchain/🔣️.json` pins OpenStudio 3.11.0, which bundles EnergyPlus 25.2.0, including platform-specific SHA-256 values. The supported targets `@semio-tech/energy-oracle-py:oracle-setup`, `:oracle-status`, and `:oracle-epjson` are declared in `✏️s/🔌️plugins/🔋️energy/🔮️oracles/📦️packages/🐍️python/📋️project.json`. The macOS arm64 OpenStudio archive is 329,156,193 bytes; Linux Ubuntu 24.04 arm64 and x86_64 are 378,199,648 and 400,204,960 bytes. Setup would download and verify that pinned archive, and needs the managed Python 3.12 environment. It was not invoked here.

The expected local binary `.🧬semio/🦑️repo/⚡️cache/oracles/openstudio-3.11.0-darwin-arm64/EnergyPlus/energyplus` is absent, as are `/Applications/EnergyPlus-25-2-0/energyplus`, `/usr/local/bin/energyplus` and `/opt/EnergyPlus-25-2-0/energyplus`; `energyplus` was not found on the current PATH. These bounded checks do not exclude an installation elsewhere or on another host. Historical ticket evidence reports previous successful runs, not current local availability.

The registered OpenStudio setup target was requested in `20261229T170524559Z-4730-nsu44o`. It captured a project graph and queued for a 640 MB grant behind other shared jobs. At the 243-second sample it had not started the setup or downloaded the simulator. The separately admitted WebAssembly release continued compiling.

The queue was cancelled before admission. The official standalone macOS arm64 archive returned HTTP 200 in `20261229T172030892Z-40962-143tb2` and its 208,738,847 bytes matched the published SHA-256 in `20261229T172109607Z-42256-tilzi6`. A managed Python extraction selected ten runtime files in `20261229T172221464Z-44826-vhduj2`. The ticket-local executable at `🗑️generated/energyplus-oracle/runtime/energyplus` reported 25.2.0 and ran both the central-air and opaque-door fixtures. OpenStudio remains uninstalled by this run. [Central-air results](central-air-ep252-fixture.md) and [opaque door results](door-ep252-oracle-results.md)

`✏️s/🔌️plugins/🔋️energy/🔮️oracles/🏃️execution/🐍️.py` validates epJSON with Python `jsonschema` against the bundled `Energy+.schema.epJSON`, then can run EnergyPlus directly with a supplied weather file and read its SQLite output. The bundled Denver EPW is under `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw`. That route currently targets BESTEST-style outputs; a central-air case needs an appropriate valid fixture, weather and relevant output requests and assertions. The [EnergyPlus CLI documentation](https://energyplus.readthedocs.io/en/v25.2.0/essentials/essentials.html) also describes `--convert-only` for IDF/epJSON and simulation with a weather file. Conversion and successful simulation are independent checks of accepted syntax and behavior, not proof of lossless round trips: compare all supported object fields, references, defaults and simulation behavior, including explicit refusal of unsupported semantics.
