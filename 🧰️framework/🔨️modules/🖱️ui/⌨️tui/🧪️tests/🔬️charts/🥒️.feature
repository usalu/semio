@capability-tui-charts
@oracle-tui-charts-d3
@comparison-ordered-json-v1
Feature: Chart Primitives Of The Terminal Target
  Sparkline, line chart, gauge and stat cell turn multi-resolution series into a cell grid. A bucket carries min, max, mean and
  last; a gap is a bucket without data. The numbers are pinned by an independent Python implementation in the committed fixture and
  recomputed by d3-scale, d3-array, d3-format and decimal.js; the rendered rows are specification snapshots of the fixture.

  @id-scale-quantization
  @level-fundamental
  @mode-differential
  Scenario: A sparkline height, a line chart dot row and a gauge bar quantize a value onto the cell grid
    Given the eighths, dot row and filled eighths vectors of shared://📈️charts/🔣️.json
    When each value is scaled onto its range, clamped and rounded half up
    Then d3-scale scaleLinear puts every value on the same level, dot row and fill as the chart scale does, and a flat range sits in the middle

  @id-level-thresholds
  @level-fundamental
  @mode-differential
  Scenario: A gauge level crosses its thresholds inclusively in both polarities
    Given the level vectors of shared://📈️charts/🔣️.json
    When a fraction is compared with the warn and critical thresholds of a high-is-bad or low-is-bad gauge
    Then d3-scale scaleThreshold names the same level for every fraction

  @id-column-resampling
  @level-fundamental
  @mode-differential
  Scenario: Coarse old buckets keep their share of time, or of the index
    Given the column vectors of shared://📈️charts/🔣️.json
    When a series whose old buckets last 60 seconds and whose recent buckets last 1 second is resampled onto columns with the axis proportional to time or to the bucket index
    Then d3-array finds the same minimum, maximum, overlap weighted mean and last value of every column, the same tier boundary columns and the same domain, and a bucket that is not a number is a gap

  @id-value-formatting
  @level-fundamental
  @mode-differential
  Scenario: Values carry their unit and the decimal sign of the language
    Given the formatting vectors of shared://📈️charts/🔣️.json
    When a count, a byte count, a percentage, a rate and a duration are formatted for English or German
    Then decimal.js and d3-format write the same text with the same unit steps, half even rounding and unit words

  @id-sparkline-vectors
  @level-fundamental
  @mode-conformance
  Scenario: A sparkline scales to the data range and a gap has its own glyph
    Given the sparkline vectors of shared://📈️charts/🔣️.json written by an independent Python renderer
    When each series is drawn with its range, aggregate and band
    Then the rows equal the committed rows, with the gap glyph for a column without data and the middle block for a flat series

  @id-sparkline-snapshots
  @level-quick
  @mode-conformance
  Scenario: A sparkline survives empty, gapped, flat, spiky, banded, narrow and ascii data
    Given the snapshots of shared://📈️charts/🔣️.json
    When empty, gapped, one point, flat, spiky and banded series are drawn at their widths and in both glyph sets
    Then every row equals the committed snapshot

  @id-sparkline-tiers
  @level-quick
  @mode-conformance
  Scenario: A sparkline follows time or the bucket index across tiers
    Given the snapshots of shared://📈️charts/🔣️.json
    When a tiered series is drawn with the axis proportional to time and to the bucket index
    Then every row equals the committed snapshot

  @id-sparkline-range-and-aggregate
  @level-quick
  @mode-conformance
  Scenario: A fixed range clamps and the aggregate chooses the statistic
    Given the snapshots of shared://📈️charts/🔣️.json
    When a series is drawn with a fixed, an automatic and a reversed range and with the mean, the max and the last value
    Then every row equals the committed snapshot

  @id-line-chart-snapshots
  @level-quick
  @mode-conformance
  Scenario: A line chart survives empty, single, flat, gapped, spiky and banded data
    Given the snapshots of shared://📈️charts/🔣️.json
    When each series is drawn with braille marks
    Then every row equals the committed snapshot

  @id-line-chart-narrow
  @level-quick
  @mode-conformance
  Scenario: A line chart shrinks to narrow widths and draws area blocks
    Given the snapshots of shared://📈️charts/🔣️.json
    When a ramp is drawn six, three and two cells wide and as filled blocks
    Then every row equals the committed snapshot

  @id-line-chart-tiers
  @level-quick
  @mode-conformance
  Scenario: A line chart separates its tiers and speaks the language and glyph set
    Given the snapshots of shared://📈️charts/🔣️.json
    When a tiered series is drawn by time, by index, with blocks, with ascii glyphs and in German
    Then every row equals the committed snapshot and the index axis marks each tier boundary with a separator

  @id-line-chart-series
  @level-quick
  @mode-conformance
  Scenario: Several series keep their dash style and get a legend
    Given the snapshots of shared://📈️charts/🔣️.json
    When two series are drawn dashed with braille marks and dotted with blocks
    Then every row equals the committed snapshot

  @id-gauge-snapshots
  @level-quick
  @mode-conformance
  Scenario: A gauge states its level in words and its thresholds as ticks
    Given the snapshots of shared://📈️charts/🔣️.json
    When a value crosses the warn and critical thresholds in English and German at every width and without data
    Then the gauge shows the localized word of the level besides its colour and drops the numbers before the bar

  @id-gauge-polarity
  @level-quick
  @mode-conformance
  Scenario: A low-is-bad gauge flags a low value
    Given the snapshots of shared://📈️charts/🔣️.json
    When free space of 5, 15 and 50 of 100 is drawn against thresholds of 10 percent and 20 percent
    Then the levels are critical, warn and ok and every row equals the committed snapshot

  @id-stat-snapshots
  @level-quick
  @mode-conformance
  Scenario: A stat cell formats value and unit in one or two rows
    Given the snapshots of shared://📈️charts/🔣️.json
    When bytes, a missing value, a rate and durations are drawn in English and German at several sizes
    Then every row equals the committed snapshot

  @id-paint-roles
  @level-quick
  @mode-conformance
  Scenario: Painting colours each mark with its role
    Given the paint expectations of shared://📈️charts/🔣️.json
    When a sparkline, a line chart, a gauge and a stat cell are painted into a cell buffer
    Then gaps are muted, each series has its role and the level colours the bar, the word and the value
