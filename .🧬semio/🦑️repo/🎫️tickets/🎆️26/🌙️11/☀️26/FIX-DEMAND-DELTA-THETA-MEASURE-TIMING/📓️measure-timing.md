# Demand Δθ Measure Timing

## Scene

Fifth curriculum video (`EnergyBalance`), Kapitel 1, `Beat2_Verlustseite` in
`🎓️teaching/🏛️architecture/⚡️energy/📊️demand/🎬️clip/🔁️recap/🐍️.py`.

The frame with title **Die Verlustseite: Transmission & Lüftung** shows innen/außen
thermometers and the live Δθ measure (`dim_arrow`) between them during the `dt` clause.

## Bug

The measure arrow was added **after** the 1.6 s thermometer fill play:

```python
self.add(th["in"]["column"], th["out"]["column"], dth_read)
self.play(..., th["in"]["level"].animate.set_value(0.75), th["out"]["level"].animate.set_value(0.5), run_time=1.6)
self.add(th["arrow"])  # late — measure pops in only once levels are done
```

Because `th["arrow"]` is an `always_redraw` of `dim_arrow` over the two column tops, it
only needs to be on the scene **before** the fill; then it grows with the Δθ span.

## Fix

Add the arrow with the columns and readout, same pattern as ventilation
`❓️need` (`gap_arrow` added before the θ animation):

```python
self.add(th["in"]["column"], th["out"]["column"], dth_read, th["arrow"])
self.play(..., levels ..., run_time=1.6)
```

Authored levels `0.75` / `0.5` still map to narrated `10 K` via `_thermo_pair`'s
`40 · (level_in − level_out)`.

## Tests

`🔁️recap/🧪️tests/🌡️delta-theta/` — source order guard + numpy oracle for 10 K.
