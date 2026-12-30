# Editor pointer fallback without a label font

The md2 native run reached 87 passing editor tests and failed `pick_targets_reports_line_and_token`. When the Canvas label shaper returns no layout, every non-indent byte offset previously returned the same x coordinate. The strict midpoint hit test therefore fell through to the line end, outside the semantic token.

The isolated md3 stage replaces that branch with the existing prefix advance heuristic, preserving the original origin and indentation. Its explicit fallback test invokes the no-shaper measurement directly and checks UTF-8 boundaries and midpoint hits. No editor role or font selection changed. The stage manifest SHA is `b1cdde58be0ff50e0eef2c305dc28166a81ce685a17273254b01029c597a9e81`; its inventory SHA is `199f48dde9807a9970fa4b6ad66e9c0a0d47cd4c28d88e475bb69e29e8f36aa6`. Canvas text is the only changed md2 file, from `65638dc57efc4ce4da54db289df7b06f5c2e86ef92572f18f3ed86c4d89b4eec` to `7b0fb48ffebf56b98414493366f0f6dd5ada1da8449043fa0e794c131a234eda`.

Native stage run `20261229T192300438Z-71671-bzh1co` has started; it has not yet established a passing result. The fallback's independent font-absent regression is included in that run.
