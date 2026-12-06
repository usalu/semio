not ready: F4 in progress (run 1 of 130 workspaces done 12/05 19:40; generator fixes D1 and D2 applied, regeneration running)

# F4: compile all plugin workspaces against the F3 chain

Overlay `/Users/ueli/semio-wave-sp/1205/F4/ov` = live (12/05 16:00) + in-flight FX19 + F1a3 + F1c + F3f..F3b7 (stage dirs of F3). Baseline overlay `ovb` = live only. Private target `1205/F4/target`, pinned nightly-2026-07-20, `CARGO_BUILD_RUSTC` set, empty wrapper, `check --offline --workspace --tests --keep-going`, serial through proof-slot. Scripts and logs: `/Users/ueli/semio-wave-sp/1205/F4/{scripts,log}`.

## Run 1 (before generator fixes)

| # | workspace | touched | rc | failed units | outcome |
|---|---|---|---|---|---|
| 000 | plugins/🏗️fem/⚙️engine/🧱️material | 1 | 0 | 0 | ok |
| 001 | plugins/🏗️fem/⚙️engine/📍node | 1 | 0 | 0 | ok |
| 002 | plugins/📐️cad/🧩️extensions/🏢️aec-building | 1 | 0 | 0 | ok |
| 003 | plugins/📐️cad/🧩️extensions/🔥️aec-building-energy | 1 | 0 | 0 | ok |
| 004 | plugins/📐️cad/🧩️extensions/🏛️aec-building-structure | 1 | 0 | 0 | ok |
| 005 | plugins/📐️cad/🧩️extensions/📐️spatial-shape | 1 | 0 | 0 | ok |
| 006 | plugins/🌊️flow/🧩️extensions/🏗️bim | 1 | 101 | 1 | red: baseline comparison pending |
| 007 | plugins/🌊️flow/🧩️extensions/📖️dictionary | 1 | 0 | 0 | ok |
| 008 | plugins/🌊️flow/🧩️extensions/🖍️draw | 1 | 101 | 1 | red: baseline comparison pending |
| 009 | plugins/🌊️flow/🧩️extensions/📃️list | 1 | 0 | 0 | ok |
| 010 | plugins/🌊️flow/🧩️extensions/🧠️logic | 1 | 0 | 0 | ok |
| 011 | plugins/🌊️flow/🧩️extensions/🧮️math | 1 | 0 | 0 | ok |
| 012 | plugins/🌊️flow/🧩️extensions/🔤️primitive | 1 | 0 | 0 | ok |
| 013 | plugins/🌊️flow/🧩️extensions/📝️text | 1 | 0 | 0 | ok |
| 014 | plugins/📜️imperative/🧩️extensions/📣️effect | 1 | 0 | 0 | ok |
| 015 | plugins/📜️imperative/🧩️extensions/🧠️logic | 1 | 0 | 0 | ok |
| 016 | plugins/📜️imperative/🧩️extensions/🧮️math | 1 | 0 | 0 | ok |
| 017 | plugins/📜️imperative/🧩️extensions/📝️text | 1 | 0 | 0 | ok |
| 018 | plugins/📖️playbook/🧩️extensions/🌀️procedural | 1 | 101 | 1 | red: baseline comparison pending |
| 019 | plugins/🏭️process/🧩️extensions/🧱️concrete | 1 | 0 | 0 | ok |
| 020 | plugins/🏭️process/🧩️extensions/🔩️metal | 1 | 0 | 0 | ok |
| 021 | plugins/🏭️process/🧩️extensions/🤖️robotic | 1 | 0 | 0 | ok |
| 022 | plugins/🏭️process/🧩️extensions/🪵️wood | 1 | 0 | 0 | ok |
| 023 | plugins/🪵️sourcing/🧩️extensions/🪵️beams | 1 | 0 | 0 | ok |
| 024 | plugins/🪵️sourcing/🧩️extensions/🧱️slabs | 1 | 0 | 0 | ok |
| 025 | plugins/🪵️sourcing/🧩️extensions/🪟️windows | 1 | 0 | 0 | ok |
| 026 | plugins/🪐️space/🫀️catalog-documents | 1 | 101 | 1 | red: baseline comparison pending |
| 027 | plugins/🧱️block | 2 | 0 | 0 | ok |
| 028 | plugins/🗄️stdio/🗿️artifacts/📚️idml | 2 | 101 | 4 | red: baseline comparison pending |
| 029 | plugins/🎪️demonstrator/🗿️artifacts/🎪️playground | 3 | 101 | 2 | red: baseline comparison pending |
| 030 | plugins/🗄️stdio/🗿️artifacts/☁️las | 3 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 031 | plugins/🏗️fem | 4 | 0 | 0 | ok |
| 032 | plugins/🧩️puzzle | 4 | 0 | 0 | ok |
| 033 | plugins/🌀️procedural/🫀️foundation | 4 | 101 | 1 | red: baseline comparison pending |
| 034 | plugins/🪐️space/🗿️artifacts/🪐️space | 4 | 101 | 1 | red: baseline comparison pending |
| 035 | plugins/🗄️stdio/🗿️artifacts/📼️avi | 4 | 101 | 2 | red: baseline comparison pending |
| 036 | plugins/🗄️stdio/🗿️artifacts/💬️bcf | 4 | 101 | 1 | red: baseline comparison pending |
| 037 | plugins/🗄️stdio/🗿️artifacts/📊️csv | 4 | 101 | 2 | red: baseline comparison pending |
| 038 | plugins/🗄️stdio/🗿️artifacts/🌐️html | 4 | 101 | 2 | red: baseline comparison pending |
| 039 | plugins/🗄️stdio/🗿️artifacts/📸️jpg | 4 | 101 | 3 | red: baseline comparison pending |
| 040 | plugins/🗄️stdio/🗿️artifacts/🧾️json | 4 | 101 | 1 | red: baseline comparison pending |
| 041 | plugins/🗄️stdio/🗿️artifacts/🧱️ply | 4 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 042 | plugins/🗄️stdio/🗿️artifacts/📑️tsv | 4 | 101 | 2 | red: baseline comparison pending |
| 043 | plugins/🗄️stdio/🗿️artifacts/🔊️wav | 4 | 101 | 3 | red: baseline comparison pending |
| 044 | plugins/🌊️flow/🧩️extensions/📐️brep | 4 | 101 | 9 | red: baseline comparison pending |
| 045 | plugins/📖️playbook/🗿️artifacts/📖️playbook | 5 | 101 | 4 | red: baseline comparison pending |
| 046 | plugins/🗄️stdio/🗿️artifacts/💾️binary | 5 | 101 | 2 | red: baseline comparison pending |
| 047 | plugins/🗄️stdio/🗿️artifacts/🌦️epw | 5 | 101 | 2 | red: baseline comparison pending |
| 048 | plugins/🗄️stdio/🗿️artifacts/🎵️mp3 | 5 | 101 | 3 | red: baseline comparison pending |
| 049 | plugins/🗄️stdio/🗿️artifacts/🎥️mp4 | 5 | 101 | 3 | red: baseline comparison pending |
| 050 | plugins/🗄️stdio/🗿️artifacts/🗽️obj | 5 | 101 | 4 | red: baseline comparison pending |
| 051 | plugins/🗄️stdio/🗿️artifacts/🔺️stl | 5 | 101 | 2 | red: baseline comparison pending |
| 052 | plugins/🗄️stdio/🗿️artifacts/🔤️txt | 5 | 0 | 0 | ok |
| 053 | plugins/🀄️wfc | 5 | 101 | 1 | red: baseline comparison pending |
| 054 | 🌎️hub | 6 | 101 | 37 | red: baseline comparison pending |
| 055 | plugins/🕸️dag/🗿️artifacts/🕸️dag | 6 | 101 | 4 | red: baseline comparison pending |
| 056 | plugins/🌍️gis/🗿️artifacts/🏔️gisterrain | 6 | 101 | 1 | red: baseline comparison pending |
| 057 | plugins/📜️imperative/🗿️artifacts/📜️procedure | 6 | 101 | 2 | red: baseline comparison pending |
| 058 | plugins/🎬️sequence/🗿️artifacts/🎬️sequence | 6 | 101 | 4 | red: baseline comparison pending |
| 059 | plugins/🗄️stdio/🗿️artifacts/🪟️bmp | 6 | 101 | 3 | red: baseline comparison pending |
| 060 | plugins/🗄️stdio/🗿️artifacts/🗜️deflate | 6 | 101 | 3 | red: baseline comparison pending |
| 061 | plugins/🗄️stdio/🗿️artifacts/🖋️dxf | 6 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 062 | plugins/🗄️stdio/🗿️artifacts/📝️md | 6 | 101 | 1 | red: baseline comparison pending |
| 063 | plugins/🗄️stdio/🗿️artifacts/🖼️tiff | 6 | 101 | 4 | red: baseline comparison pending |
| 064 | plugins/➗️mathematical/🗿️artifacts/➗️equation | 7 | 101 | 4 | red: baseline comparison pending |
| 065 | plugins/🪐️space/🗿️artifacts/🏠️home | 7 | 101 | 1 | red: baseline comparison pending |
| 066 | plugins/🗄️stdio/🗿️artifacts/🎞️gif | 7 | 101 | 2 | red: baseline comparison pending |
| 067 | plugins/🗄️stdio/🗿️artifacts/📷️png | 7 | 101 | 3 | red: baseline comparison pending |
| 068 | plugins/🔱️trinity/🗿️artifacts/♻️rewriting | 7 | 101 | 1 | red: baseline comparison pending |
| 069 | plugins/🌿️vcs/🗿️artifacts/🌿️vcs | 7 | 101 | 4 | red: baseline comparison pending |
| 070 | plugins/🀄️wfc/🗿️artifacts/🔲️grid2d | 7 | 101 | 1 | red: baseline comparison pending |
| 071 | plugins/💡️reasoning/🗿️artifacts/🔌️wires | 8 | 101 | 2 | red: baseline comparison pending |
| 072 | plugins/🗄️stdio | 8 | 101 | 3 | red: baseline comparison pending |
| 073 | plugins/🗄️stdio/🗿️artifacts/📽️pptx | 8 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 074 | plugins/🗄️stdio/🗿️artifacts/📰️xml | 8 | 101 | 5 | red: baseline comparison pending |
| 075 | plugins/🗄️stdio/🗿️artifacts/🎒️zip | 8 | 101 | 1 | red: baseline comparison pending |
| 076 | plugins/🀄️wfc/🗿️artifacts/◻️2d | 9 | 101 | 2 | red: baseline comparison pending |
| 077 | plugins/🀄️wfc/🗿️artifacts/🧱️grid3d | 9 | 101 | 4 | red: baseline comparison pending |
| 078 | plugins/✒️writer/🗿️artifacts/✒️writer | 9 | 101 | 1 | red: baseline comparison pending |
| 079 | plugins/🎞️animate/🗿️artifacts/🎬️presentation | 10 | 101 | 2 | red: baseline comparison pending |
| 080 | plugins/🪵️sourcing/🗿️artifacts/🗂️curation | 10 | 0 | 0 | ok |
| 081 | plugins/🗄️stdio/🗿️artifacts/📜️docx | 10 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 082 | plugins/🗄️stdio/🗿️artifacts/🎨️svg | 10 | 101 | 2 | red: baseline comparison pending |
| 083 | plugins/🀄️wfc/🗿️artifacts/🖼️bitmap | 10 | 101 | 4 | red: baseline comparison pending |
| 084 | plugins/🎥️shooting/🗿️artifacts/🎥️shooting | 11 | 101 | 2 | red: baseline comparison pending |
| 085 | plugins/🀄️wfc/🗿️artifacts/🧊️3d | 11 | 101 | 4 | red: baseline comparison pending |
| 086 | plugins/🌊️flow/🗿️artifacts/🌊️flow | 12 | 101 | 10 | red: baseline comparison pending |
| 087 | plugins/🔱️trinity/🗿️artifacts/🔌️jack | 12 | 101 | 2 | red: baseline comparison pending |
| 088 | plugins/📋️forms/🗿️artifacts/📋️forms | 13 | 101 | 2 | red: baseline comparison pending |
| 089 | plugins/🌍️gis/🗿️artifacts/🗺️gismap | 13 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 090 | plugins/📕️norm/🗿️artifacts/🏭️vdi3805 | 14 | 101 | 1 | red: baseline comparison pending |
| 091 | plugins/🗒️note/🗿️artifacts/🗒️note | 14 | 101 | 2 | red: baseline comparison pending |
| 092 | plugins/🏭️process/🗿️artifacts/🧊️process3d | 15 | 0 | 0 | ok |
| 093 | plugins/🏛️architect/🗿️artifacts/🏛️program | 16 | 101 | 11 | red: baseline comparison pending |
| 094 | plugins/🧱️block/🗿️artifacts/◻️2d | 16 | 101 | 6 | red: baseline comparison pending |
| 095 | plugins/📕️norm/🗿️artifacts/🧱️din4108 | 16 | 101 | 2 | red: baseline comparison pending |
| 096 | plugins/📕️norm/🗿️artifacts/📇️iso16757 | 16 | 101 | 1 | red: baseline comparison pending |
| 097 | plugins/📕️norm/🗿️artifacts/⚡️din18599 | 17 | 101 | 2 | red: baseline comparison pending |
| 098 | plugins/🌀️procedural/🗿️artifacts/🌀️generation2d | 18 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 099 | plugins/🧱️block/🗿️artifacts/🖐️5d | 19 | 101 | 6 | red: baseline comparison pending |
| 100 | plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly | 19 | 101 | 3 | red: baseline comparison pending |
| 101 | plugins/📕️norm/🗿️artifacts/🌬️din16798 | 19 | 101 | 1 | red: baseline comparison pending |
| 102 | plugins/🧩️puzzle/🗿️artifacts/◻️2d | 19 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 103 | plugins/🖨️raster/🗿️artifacts/🖨️raster | 20 | 101 | 1 | red: baseline comparison pending |
| 104 | plugins/🗄️stdio/🗿️artifacts/📐️step | 20 | 101 | 3 | red: baseline comparison pending |
| 105 | plugins/🧱️block/🗿️artifacts/🧊️3d | 22 | 101 | 7 | red: baseline comparison pending |
| 106 | plugins/🏗️fem/🗿️artifacts/◻️2d | 22 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 107 | plugins/🏗️fem/🗿️artifacts/🧊️3d | 22 | 0 | 0 | ok |
| 108 | plugins/🗄️stdio/🗿️artifacts/🖊️dwg | 23 | 101 | 1 | red: baseline comparison pending |
| 109 | plugins/📏️layout/🗿️artifacts/📏️layout | 24 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 110 | plugins/🧩️puzzle/🗿️artifacts/🖐️5d | 24 | 101 | 1 | red: baseline comparison pending |
| 111 | plugins/📕️norm | 26 | 0 | 0 | ok |
| 112 | plugins/📐️cad/🗿️artifacts/📐️cad | 29 | 101 | 2 | red: baseline comparison pending |
| 113 | plugins/🗄️stdio/🗿️artifacts/📕️xlsx | 30 | 101 | 5 | red: baseline comparison pending |
| 114 | plugins/🗄️stdio/🗿️artifacts/🏗️ifc | 31 | 101 | 6 | red: baseline comparison pending |
| 115 | plugins/🧩️puzzle/🗿️artifacts/🧊️3d | 32 | 0 | 0 | ok |
| 116 | plugins/🗄️stdio/🗿️artifacts/🧊️gltf | 32 | 101 | 5 | red: baseline comparison pending |
| 117 | plugins/🖍️draw/🗿️artifacts/🖍️drawing | 33 | 101 | 0 | no units: cargo resolve/download failure (environment, offline registry) |
| 118 | plugins/📕️norm/🗿️artifacts/🪨️en1996 | 37 | 101 | 1 | red: baseline comparison pending |
| 119 | plugins/📕️norm/🗿️artifacts/🧩️en1994 | 38 | 101 | 1 | red: baseline comparison pending |
| 120 | ✏️s | 40 | 101 | 1 | red: baseline comparison pending |
| 121 | plugins/📕️norm/🗿️artifacts/⚖️en1990 | 41 | 0 | 0 | ok |
| 122 | plugins/📕️norm/🗿️artifacts/🏛️en1992 | 45 | 101 | 1 | red: baseline comparison pending |
| 123 | plugins/📸️remodel/🗿️artifacts/📸️remodeling | 47 | 101 | 8 | red: baseline comparison pending |
| 124 | plugins/📕️norm/🗿️artifacts/🪵️en1995 | 48 | 101 | 1 | red: baseline comparison pending |
| 125 | plugins/🌀️procedural/🗿️artifacts/🧊️generation3d | 48 | 101 | 13 | red: baseline comparison pending |
| 126 | plugins/🔋️energy | 50 | 101 | 5 | red: baseline comparison pending |
| 127 | plugins/🗄️stdio/🗿️artifacts/📖️pdf | 54 | 101 | 3 | red: baseline comparison pending |
| 128 | plugins/📕️norm/🗿️artifacts/🌍️en1997 | 58 | 101 | 1 | red: baseline comparison pending |
| 129 | plugins/📕️norm/🗿️artifacts/🪶️en1999 | 59 | 101 | 1 | red: baseline comparison pending |
| 130 | plugins/📕️norm/🗿️artifacts/🏋️en1991 | 78 | 101 | 1 | red: baseline comparison pending |
| 131 | plugins/📕️norm/🗿️artifacts/🫨️en1998 | 85 | 101 | 1 | red: baseline comparison pending |
| 132 | plugins/🔋️energy/🗿️artifacts/🔋️model | 87 | 101 | 43 | red: baseline comparison pending |
| 133 | plugins/🗄️stdio/🗿️artifacts/🧿️semio | 163 | 101 | 1 | red: baseline comparison pending |
| 134 | plugins/📕️norm/🗿️artifacts/🔩️en1993 | 177 | 101 | 3 | red: baseline comparison pending |
| 135 | plugins/🏙️bim/🗿️artifacts/🏢️model | 239 | 101 | 1 | red: baseline comparison pending |
