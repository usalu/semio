# Language switch resource

The renderer LanguageSwitch locale resource was absent, preventing graph loading. Added the exact English and German locale names and Play prompts in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch/🔣️.json`. Creation used an exclusive hard link from a flushed temporary file, so an arriving source was not overwritten (receipt `20261227T044912318Z-19992-daa6qv`). The directory itself was absent and was created first; the initial guarded attempt left no resource (receipt `20261227T044858438Z-16559-pm2i93`).

Ajv independently validated a closed two-locale object with required nonempty `name` and `prompt` fields, and exact canonical names/prompts (receipt `20261227T044925235Z-23289-wri3ke`). No heavy build was run.

## React owner recovery

The missing React LanguageSwitch owner was recovered byte-for-byte from g1-m17, SHA-256 `b4273bb56196b5b81008a740e31dfb5b3172d6723a8dd6fbb26af7d39f27fef4`, by exclusive no-overwrite link (read receipt `20261227T053209264Z-54243-dimakr`, install receipt `20261227T053230108Z-57865-pw21i1`). The focused actual React server-render/change test passes 1 test / 10 assertions for localized labels, explicit locale, no-op/invalid/locked changes and legitimate locale updates (receipt `20261227T053320204Z-65602-6uhthj`); framework locale list and styling props are isolated in the test.
