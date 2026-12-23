# 🧩️ Contributing a question kind to Forms

Any plugin adds a question kind by contributing to the `forms.questionKind` topic. Forms needs no change and no dependency on the plugin.

## Contract

The payload is defined by [the contribution schema](🧬️schema/🔣️contribution.json). The same [fixture](🧪️tests/🧫️fixtures/🔣️registry.json) drives the Rust and the TypeScript registry.

| Field | Meaning |
|---|---|
| `appId` | the plugin's app that renders the two bodies |
| `questionKind` | the kind stored in the question; must not be a built-in kind |
| `label` | `native` and `reuse`, each with `en` and `de` |
| `iconId` | catalogue icon |
| `paramsBodyKey` | body of the parameter editor |
| `previewBodyKey` | body of the live preview |
| `defaultValueJson` | optional JSON object used while a question has no `params` of its own |

```rust
bundle.contributes_topic("forms.questionKind", DslValue::object([...]));
```

The plugin also declares `contributes = ["forms.questionKind"]` in its component package.

## Resolution

- A payload that does not satisfy the schema is refused and named to the author.
- A built-in kind cannot be contributed.
- When several plugins contribute one kind, the lowest plugin id owns it; the others are named to the author.
- Without a provider the question shows that its extension is unavailable.

## Surfaces

Forms mounts both bodies as extension slots. Each body receives `ViewModel.extension_input_json`: `bodyKey` and `paramsJsonChunks`, whose joined text satisfies [the render schema](🧬️schema/🔣️.json).

| `surface` | Meaning | Write parameters with |
|---|---|---|
| `blueprint` | the author edits the definition | `patchQuestions` on `controllerId`: `questionIds`, `field: "param"`, `paramKey`, `value` |
| `try` with `windowId` | a respondent answers | `setTryValue` on `controllerId`: `key`, `paramKey`, `windowId`, `windowKindId`, `value` |
| `try` without `windowId` | read-only view | nothing |

A body owns its own computation. It shows progress, offers cancellation and says why it failed, in the requested locale.

## Answers

An extension answer is an object of parameter values; a question nobody touched has no answer. Responses and exports list it as `name: value` pairs; names starting with `__` are authored documents and are left out.

## Example

The procedural playbook extension (`📖️playbook/🧩️extensions/🌀️procedural`) contributes `buildingComponent`, `flow` and `procedural3d`.
