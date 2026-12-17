# Retained Cargo child origin

The authenticated Hub release runs with the held replica as its issued repository root and the live checkout as its machine storage root. CAD catalog materialization uses the private source checkout and an owned preparation overlay for component recipes. The previous recipe projection required the issued repository root and the issued original root both to equal the retained overlay owner workspace. A legitimate pinned release failed that assertion.

The recipe bridge still requires the issued repository root to equal its retained workspace. It projects the retained overlay as both the child repository and code roots, the bridge's held cut as the source root, and the parent's issued original root as the machine origin. The original native grant and script arguments travel unchanged in the child envelope.

The neutral fixture covers a live caller, a pinned caller with a different machine origin, and refusal when the overlay claims either the machine checkout or a foreign source as its owner. SQLite computes the expected projection from the fixture, and Ajv validates the issued native caller against its schema. The old implementation failed the pinned row in `20261216T082218795Z-48164-xrizdm`. The updated replay suite passed **13 tests and 83 assertions** in `20261216T082444837Z-50542-d7efqk`, including transport of the pinned caller's issued envelope through a real bounded child.

The changed files are under the Cargo preparation custody owner at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody`. The implementation is `🟦️.ts` and the fixture and replay harness are `📸️replay/🧪️tests/🔣️.json` and `📸️replay/🧪️tests/🟦️.test.ts`. The already running browser cut predates the change.
