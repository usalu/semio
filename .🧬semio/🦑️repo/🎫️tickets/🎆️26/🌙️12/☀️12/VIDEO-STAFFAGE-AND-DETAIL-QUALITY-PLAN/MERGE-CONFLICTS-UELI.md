# Conflicts with Ueli's branch, 30 December 2026

Simulated merge of `🦢niloufar/⛳wip-from-ueli-748` (d7b918144da, 🚩️005) with `🐙ueli/⛳wip` (3647b391ae9, 🚩️794) in a temporary copy. Common start: 3cde99d423d (🚩️748). Nothing was merged, committed or pushed.

- 66 files were changed on both sides: 18 merge by themselves, **48 conflict**, all in the energy folder. 24 of the 48 are scene files.
- Ueli's last change in the energy folder is 🚩️779 (20 December).

## Not reported by Git

- **Primary energy factor for electricity:** 1.5 here (GModG from 1 January 2027), 1.8 on Ueli's side. It changes the results: gas 125 → 138 against 140 → 154, heat pump 47 against 56.
- **Gas boiler:** e_g 1.05 here, 1.18 (and 1.07) on Ueli's side.
- **`_din_ref`:** Ueli replaced it with the shared `reference_chip`. Preferring this branch in every conflict leaves calls without a definition in solar-radiation, convection, primary-energy, recap and practice.
- **Same choice, further missing names:** `_regroup` (system-losses, certificate), `Q_H_KWH_A` and `_outdoor_series` (demand-power), `demand_power` (demand chain test).
- **Posters:** Ueli stores them per language in `🖼️posters/de` and `🖼️posters/en`. The posters here still use the old folder.
- **Voice:** Ueli's `synthesize_clause_audio` needs a `language`, and `TTS_BACKEND` chooses `cloud` or `system`. Thorsten should become a third choice.
- All staffage casts and assets used here also exist after the merge.

## Suggested order

1. Voice, roadmap and staffage list. 2. Scene files, one video at a time: text, numbers and pictures from this branch, `reference_chip` and the technical changes from Ueli. 3. Render the posters again instead of merging them. 4. Tests and one render per video.

## Conflicting files

- `❄️cooling/🎬️clip/☀️solar-radiation/🐍️.py`
- `❄️cooling/🎬️clip/🌤️summer-strategy/🐍️.py`
- `❄️cooling/🎬️clip/👥️internal-gains/🐍️.py`
- `❄️cooling/🎬️clip/📐️system-sizing/🐍️.py`
- `🌬️ventilation/🎬️clip/⚙️mechanical/🐍️.py`
- `🌬️ventilation/🎬️clip/❓️need/🐍️.py`
- `🌬️ventilation/🎬️clip/🌡️heat-flow/🐍️.py`
- `🌬️ventilation/🎬️clip/📦️volume/🐍️.py`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_01_WarumLueften.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_01_WarumLueften.png`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_02_Luftmenge.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_02_Luftmenge.png`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_03_WaermestromLuft.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_03_WaermestromLuft.png`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_04_NatuerlicheLueftung.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_04_NatuerlicheLueftung.png`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_05_MechanischeLueftung.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_05_MechanischeLueftung.png`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_06_Uebergabe.json`
- `🌬️ventilation/🎬️clip/🖼️posters/Ventilation_06_Uebergabe.png`
- `🌬️ventilation/🎬️clip/🤝️handoff/🐍️.py`
- `🌬️ventilation/🎬️clip/🧪️architecture/🐍️.py`
- `🌬️ventilation/🎬️clip/🪟️natural/🐍️.py`
- `🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json`
- `🏗️authoring/🎨️visuals/🧪️tests/🔣️staffage_only.json`
- `🏗️authoring/🔊️speech/🐍️.py`
- `🏗️authoring/🔊️speech/🧪️tests/🗣️lexicon/🐍️.py`
- `🏗️authoring/🗺️roadmap/🐍️.py`
- `📊️demand/🎬️clip/README.md`
- `📊️demand/🎬️clip/♨️system-losses/🐍️.py`
- `📊️demand/🎬️clip/⚖️regulations/🐍️.py`
- `📊️demand/🎬️clip/⚡️demand-power/🐍️.py`
- `📊️demand/🎬️clip/🏭️primary-energy/🐍️.py`
- `📊️demand/🎬️clip/🏭️primary-energy/🧪️tests/🔣️scale.json`
- `📊️demand/🎬️clip/🏷️certificate/🐍️.py`
- `📊️demand/🎬️clip/🔁️recap/🐍️.py`
- `📊️demand/🎬️clip/🧪️practice/🐍️.py`
- `📊️demand/🎬️clip/🧪️tests/🔗️chain/🐍️.py`
- `📊️demand/🎬️clip/🧪️tests/🔗️chain/🔣️.json`
- `🔥️heating/🎬️clip/☀️solar-gains/🐍️.py`
- `🔥️heating/🎬️clip/🌬️convection/🐍️.py`
- `🔥️heating/🎬️clip/👥️internal-gains/🐍️.py`
- `🔥️heating/🎬️clip/🧮️calculation/🐍️.py`
- `🔥️heating/🎬️clip/🧮️calculation/🧪️tests/🐍️.py`
- `🔥️heating/🎬️clip/🧱️conduction/🐍️.py`
- `🔥️heating/🎬️clip/🧲️fundamentals/🐍️.py`
- `🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py`
- `🧲️physics/🎬️clip/🧲️fundamentals/🧪️tests/🔣️.cases.json`
