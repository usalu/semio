# Render Heating, Cooling, and Physics Finals

Full high-quality (`final` = 1080p30, full morphs) German speaker masters.

```sh
bun -- 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts render \
  --language de --video heating --profile final --audience speaker \
  --force --jobs 2 --output-root ./videos --no-play --log-output

bun -- 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts render \
  --language de --video cooling --profile final --audience speaker \
  --force --jobs 2 --output-root ./videos --no-play --log-output

bun -- 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts render \
  --language de --video physical_fundamentals --profile final --audience speaker \
  --force --jobs 2 --output-root ./videos --no-play --log-output
```

Deliverables under `videos/final/de/speaker/rendered/`:
- `Full_Heating_Demand_speaker_de_1080p30.mp4`
- `Full_Cooling_speaker_de_1080p30.mp4` (name from pipeline)
- `Full_Physical_Fundamentals_speaker_de_1080p30.mp4`
