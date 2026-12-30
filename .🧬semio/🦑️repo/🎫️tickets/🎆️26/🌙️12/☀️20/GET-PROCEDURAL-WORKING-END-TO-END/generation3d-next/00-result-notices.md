# 📣️ Result notices: "here is the result, and this is what was adjusted"

A notice is `{code, params, text:{en,de}}` (schema `⚠️diagnostic/📣️notice/🧬️schema/🔣️.json`). `code` is a stable dotted id, `params` are named strings (`[a-z][A-Za-z0-9]*`), both sentences are written by the author. Refuse only input without a sensible answer; no notices means nothing was adjusted.

## Kernel / 2D / artifacts (crate `semio-framework-diagnostic`, a leaf: depend on it freely)

```rust
use semio_framework_diagnostic::notice::{Notice, Noticed};

fn export_drawing(drawing: &Drawing) -> Noticed<String> {
    let (svg, skipped) = write_svg(drawing);
    let result = Noticed::plain(svg);
    if skipped == 0 { return result; }
    result.with(Notice::new("export.textSkipped", &[("count", skipped.to_string())], format!("{skipped} texts were left out of the export."), format!("{skipped} Texte fehlen im Export.")))
}
```

A generation artifact stores `notices: Vec<Notice>` (it implements `ToValue`/`FromValue`).

## Flow operator (`neural_engine`)

```rust
fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
    let solid = kernel_fillet(input)?;
    Ok(with_notices(channel_output("solid", solid.value), &solid.notices))
}
```

Declare no channel for it. The notices live under the reserved output key `$notices`, so cache, eval JSON and extension wires keep them. A node run once per item answers `$notices` as a list with one entry per item (null where nothing was adjusted). Wires carry channels only: downstream inputs never see `$notices`.

## Reading

Rust: `output_notices(&output)` gives `{item, notice}` in item order; `output_notice_line(&output, locale)` gives one line. The flow host writes that line into `DagNodeFacts::notice`; a node shows it in its footer at the detail zoom level, unless it has an error. Unknown locale: nothing.

```ts
import { noticeLine, readNotices } from "@semio-tech/framework-diagnostic-ts/notice";

const line = noticeLine(readNotices(evaluation[nodeId].out), "de");
```

## Not covered

- Notices of nodes inside a function or cluster body are not carried to the calling node.
- No separate badge icon, warning colour or outline/inspector entry; only the footer line.

## Verdict needed (no cargo or repo command was run)

`semio-framework-diagnostic` (`notice::tests`), `semio-os-kernel-neural-engine` (`notice_laws` in unit tests), `semio-os-flow-host-node-facts`, `semio-os-infinite-board-dag-model` and `-dag-host` (test literals), check of `semio-os-kernel-neural-engine-model`. `Cargo.lock` gains one dependency line. TypeScript: `bun test ⚠️diagnostic/📣️notice/🧪️tests/🟦️.ts` (run here only under Node's test runner with `node:sqlite`: 2 pass; `tsc --strict` clean).
