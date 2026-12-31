# Selective Chapter Re-render + Concat

Stopped full-force `--video heating|cooling|physical_fundamentals` (every scene).

## Chapters to force-render
| Video | Chapters | Why |
| --- | --- | --- |
| heating | `Heating_01_Introduction` | wall/roof `construction_layers` (source 2026-12-10) |
| heating | `Heating_04_InternalGains` | formula clearance on rooms (source 2026-12-09; clip still Dec 8) |
| cooling | `Cooling_02_InternalGains` | desk/laptop/shades (clip still Dec 8) |
| cooling | `Cooling_03_TransmissionHumidity` | thermal-mass summer flash (clip still Dec 8) |
| physical_fundamentals | `PhysicalFundamentals_FullSection` | Detail A + summer FadeOut (single chapter) |

## Reuse without re-render
- `Heating_02_Conduction.mp4` already rebuilt 2026-12-09 15:03 after ψ fix
- Unchanged chapters (`Heating_03/05/06`, `Cooling_01/04/05/06`) kept

## Then
`--concat-only` per video → publish `videos/final/de/speaker/rendered/Full_*_speaker_de_1080p30.mp4`
