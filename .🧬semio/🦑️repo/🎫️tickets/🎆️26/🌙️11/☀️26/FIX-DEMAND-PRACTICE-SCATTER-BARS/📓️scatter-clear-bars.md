# Demand Practice Scatter Clears Bar Segments

## Scene

`Beat1` scatter (`real_punkt` / `streuung`) after the house + stacked bars.

## Bug

`calc_segs` (red / cyan / orange / yellow plates) morphed into the x-axis but
were not removed, so they stayed on the plot over the diagonal.

## Fix

- Freeze `calc_segs` / `meas_frozen` with the scenery before the morph.
- Fade streams with scenery.
- `self.remove(...)` every segment after the morph play.

## Tests

`📉scatter-clear-bars/`
