# BREP spline span tuple repair

The sixth release compiler produced seven cascading errors in spline preview because the span provider returns (start: f64, end: f64, segment: RationalBezier3), while the consumer bound the first value as the segment. The live consumer now binds (start, end, segment); comparison with the frozen source confirms this is exactly one changed line (receipt 20261228T110116718Z-26104-axx3e4).

An independent tree-sitter Rust AST check reads both actual provider and consumer and validates the bound positions against the neutral tuple contract. It rejects the frozen source (20261228T110233678Z-50918-9axhcq) and accepts live source (20261228T110237911Z-52276-zf4371). This check is not a Rust typecheck or runtime geometry test. No native build was started; the next admitted release compile must validate the full crate.
