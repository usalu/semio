# Spot Weld Contract

A spot weld joins two distinct live members. The upper revision is the step input; `lower_input` records the lower revision explicitly. The operation retains electrode radius, nugget radius, lower and upper penetration, stroke, maximum stack, throat reach and tool pose. The initial physical solver uses NegativeX throat approach. Derived contact and joint results are replay state, not serialized rows.

The dependent staging assumes the prospective `PlaceMember` event at SQLite table 59, then assigns spot-weld measure table 60 and recipe table 61. The retained host counts the lower-input string, and Flow, native SQLite and TypeScript SQLite preserve both inputs and every numeric setting. Tests use `🧬️schema/💡️inferences/🧪️tests/🧫️cases/spot-weld-contact.json`.

`compose-spot.mjs` verifies the virtual member overlay and prepares anchors for the post-member tree. This candidate is not an apply authorization or a complete feature: material/contact proof, persistent physical identities, cross-input reorder/delete validation, replay, language schemas, catalog and two-member UI remain necessary.
