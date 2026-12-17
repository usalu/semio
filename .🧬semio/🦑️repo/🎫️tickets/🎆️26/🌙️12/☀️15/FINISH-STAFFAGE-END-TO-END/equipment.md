# Equipment and Vehicles

The release worker’s `findingsOfText` returned zero findings for all nine catalog documents. The repairs address the 1∶500 body, structural and thermal geometry where applicable. The expansion valve also required 1∶200 repairs and separate drawn inlet, head and stem parts to retain their physical widths. The bicycle steering assembly now uses three structural spans per handlebar. No styles or validators were changed.

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/evaporative-humidifier/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/expansion-valve/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/finned-heat-exchanger/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/plate-heat-exchanger/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/scissor-lift/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/scroll-compressor/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏗️machinery/sorption-wheel/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🚜️vehicles/city-bicycle/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🚜️vehicles/electric-kick-scooter/🔣️.json`

## Print and silhouette verification

The limited run of `measure-equipment.ts` with RELEASE=1 passed all nine catalog documents and all ten requested scale entries. The default profile returned zero print violations and all views cleared 0.95 IoU. The lowest value was 0.95249 for the scooter front. The six drawings adjusted were city bicycle, electric kick scooter, evaporative humidifier, expansion valve, plate heat exchanger and scroll compressor. The bicycle also received wider chainstays.

## Styled views

Of 50 styled entries only the aquarell scooter needed an adjustment. Explicit section rotations keep the folding stem continuous through its bend. The rendition validator found no issues and measure-styles.ts returned 0.99235, 0.99999 and 0.99950 for elevation, front and plan.

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🚜️vehicles/electric-kick-scooter/🎭️styles/aquarell/🔣️.json`

## Appliances

The 26 affected style and scale entries passed validateRendition and all 78 views reached 0.95 IoU or above. The smallest overlap was 0.95159 in the retro microwave front. The selected outlines reuse authored details from the finer drawings, including feet, pallets, controls and panels. The radiator fin count and spacing follow each coarse model. The ticket runner is `measure-appliances.ts`.

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/room-thermostat/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/room-thermostat/🎭️styles/goofy/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/shower-head/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/thermostatic-radiator-valve/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/thermostatic-radiator-valve/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-dishwasher/🎭️styles/aquarell/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-dishwasher/🎭️styles/manga/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-dishwasher/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-electric-cooker/🎭️styles/aquarell/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-electric-cooker/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-electric-cooker/🎭️styles/manga/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-electric-cooker/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-electronic-organ/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-microwave-oven/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-microwave-oven/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-oil-filled-radiator/🎭️styles/aquarell/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-oil-filled-radiator/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-oil-filled-radiator/🎭️styles/goofy/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-oil-filled-radiator/🎭️styles/manga/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-oil-filled-radiator/🎭️styles/retro/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-sewing-machine/🎭️styles/futuristic/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-sewing-machine/🎭️styles/manga/🔣️.json`
