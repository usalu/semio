# Re-render Kühlung Preview Full

## Result

Full lowest-quality Kühlung (preview 480p15, German speaker):

`/Users/niloufarghandehariyoon/Developer/semio/videos/preview/de/speaker/rendered/Full_Cooling_speaker_de_480p15.mp4`

- Size: 17 MiB
- Duration: ~17 min 11 s
- All six chapters force-re-rendered, then stream-copied into the master.

## Note

Pipeline `concat-only` / poster capture failed because UI styling tokens
(`🤖️generated/🔤️tokens`) and icon generated barrels are missing for the
browser presentation renderer. Chapter Manim clips were complete; the master
was assembled with ffmpeg concat of:

1. Cooling_01_HeatingVsCooling
2. Cooling_02_InternalGains
3. Cooling_03_TransmissionHumidity
4. Cooling_04_SolarRadiation
5. Cooling_05_Systemauslegung
6. Cooling_06_Sommerstrategie
