# 🧫️ ESICUP strip-packing instances

`<emoji><name>/🔣️.json` (for example `🏊️swim`): `{name, stripHeight, publishedBestDensity, publishedBestLength, source, items:[{id, quantity, orientationsDegrees, outline}]}`. Lengths are in instance units, outlines are open rings (the last point joins the first). The benchmark `🧪️tests/🏁️bench` reads this folder, or the directory named by `NEST_BENCH_DATA` with the same layout.

## Data and licence

- Geometry: [Oscar-Oliveira/OR-Datasets](https://github.com/Oscar-Oliveira/OR-Datasets), `Cutting-and-Packing/2D-Irregular/Datasets`, the common JSON conversion of the ESICUP sets; MIT licence (text below), retrieved 2026-12-23. Changes: reduced to the schema above, closing point dropped.
- The original files are published by [ESICUP/datasets](https://github.com/ESICUP/datasets) under CC0-1.0.
- Origin: `albano` Albano and Sapuppo 1980; `jakobs1` Jakobs 1996; `shapes0`, `shirts`, `swim`, `trousers` Oliveira, Gomes and Ferreira 2000 (OR Spektrum 22, 263-284); `shirts` and `swim` were first used by Dowsland, Dowsland and Bennell 1998.

## Published bests

- `publishedBestDensity` (percent): Table 3, column "sparrow ρ", of Gardeyn, Vanden Berghe and Wauters, [An open-source heuristic to reboot 2D nesting research](https://arxiv.org/abs/2509.13329).
- `publishedBestLength`: the width printed in the matching record drawing [sparrow `data/records/final_best_<name>.svg`](https://github.com/JeroenGar/sparrow/tree/main/data/records) (MIT).
- Those records allow 20 minutes on 3 threads. For `jakobs1` and `shapes0` sparrow widened the strip from 40 to 40.004, so their published values are not reachable exactly at height 40.

## OR-Datasets licence

MIT License

Copyright (c) 2018 Óscar António Maia de Oliveira

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
