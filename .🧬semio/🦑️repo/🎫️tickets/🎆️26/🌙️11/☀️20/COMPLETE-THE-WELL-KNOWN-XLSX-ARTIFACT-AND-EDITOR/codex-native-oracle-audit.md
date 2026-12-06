# Native and Oracle Audit

The independent fixture generator at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🔮️oracles/🔭️third-party-generators/🐍️.py` documents `repo tools exec uv -- run --frozen --no-dev --group test --python <3.14 interpreter> python <this file> verify`. It regenerates and checks strict and transitional relationship-base fixtures, six base grid mutations, and an unreferenced shared-string case using openpyxl and lxml.

The native XLSX aggregate and subset crates are `semio-s-artifact-stdio-xlsx`, `semio-s-artifact-stdio-xlsx-base`, `semio-s-artifact-stdio-xlsx-strict`, and `semio-s-artifact-stdio-xlsx-transitional`. Existing current-checkout evidence, including native calculation and interchange checks, independent openpyxl validation, browser journeys and the published Office digest, is recorded in `codex-xlsx-current-verification.md`. These checks were not rerun in this read-only audit.

The older `claude-e2e-gaps-2026-11-28.md` reports a host/guest windowing flicker for sheets with roughly 49 or more used rows. That report explicitly says the issue was then unfixed; current status requires a fresh reproduction, since later changes may have resolved it. The same report records passing en/de browser journeys and third-party formula checks.

`repo search xlsx` did not return results within its initial ten-second execution window. Source and ticket inspection used the requested native fallback. No production files were changed.
