# Mesh resume opening

The mounted mesh wrapper kept its previous ready value when a user canceled a mesh that was still suspended in the renderer. Resuming exposed the child once before the replacement source’s layout effect could begin. A jsdom scene fixture counted a render against the first opening during that gap.

Resume now marks the source pending in the same update that removes cancellation. The child can render after the reopened source reaches readiness. Requests without an opening port keep their original flow.

The neutral opening-generation fixture ran the actual wrapper, cancellation registry and React Suspense with a controlled mesh child. The previous implementation performed an extra first-opening render. The resumed source, HTTP refusal and mounted Grid cases passed together after the fix. No GPU or Chromium was used.
