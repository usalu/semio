# WGPU presented media work slices

The native and browser frame hosts route snapshot publication through the same original-caller presenter. The host lends the presenter the turn's remaining fuel and up to half the interactive step ceiling. The Media phase previously advanced just one roster unit before returning to the host. Loan admission, accepted-tree traversal, descriptor measurement, and loan return each span multiple units. Even an empty roster walked all 64 fixed-capacity loan entries before donating its output.

The media collector now runs up to 256 paid units within that existing work loan. It checks the caller's budget before each unit and yields as soon as a unit reports pending without spending work or retained stock. The presenter still yields immediately after releasing the roster for input publication. Loan return visits the admitted surface positions only.

Input arrival starts paid retirement, and retirement remains selected if the input queue temporarily empties. Input publication resumes after the collector returns its loans. After donation, final retirement consumes only the collector's own storage and accepts changes to the source geometry.

The shared JSON fixture specifies a zero-stock turn, a three-unit work loan, and the empty roster result. The native regression checks the actual roster, compares its canonical measured output with serde_json, and changes accepted input geometry between donation and final retirement. The presenter state regression checks input arrival, an empty input turn during retirement, and publication after loan return.

Two standalone Rust tests passed. One compiled the production presenter state implementation with the repository test body. The other compiled the production slice driver with a controlled context and checked the shared fixture's paid and unfunded budgets, an expired deadline, paid retirement, and the 256-unit ceiling. The affected source changes also passed the whitespace check.

The focused repository Cargo run reached the compiler, then spent its first nine units rebuilding dependencies with zero cache hits. I cancelled that cold native run to keep renderer build capacity available. The full native media regression did not run.
