# Keyboard recovery after loss of the writer

The cover previously cancelled window-capture Enter and Space for the two recovery
buttons in the shell toolbar. The buttons stayed clickable with a pointer. The lost
cover now permits unmodified activation keys for the marked Save File and Open as a
copy controls. Editor siblings stay inert, ordinary shell actions remain blocked, and
the handing-over phase retains its input policy.

The neutral five-row recovery-key corpus drives the real save-state component, the
real editor cover and Testing Library user-event. Before the fix, the two restoration
cases recorded zero clicks. After the fix, all 92 Document Library component tests pass.
An independent SQLite predicate matches all five activation expectations.
