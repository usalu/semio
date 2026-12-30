# Captured ShellHost Browser Store boot

The candidate Chromium run `20261227T081730346Z-62316-55fmp9` reached the document shell and threw `localDataDir is not defined`. The captured `buildScopeState` invokes the Browser Store predicate while binding the Document Library at startup. Both that startup gate and the import gate read an undeclared bare `localDataDir`. The captured owner accepts one flag argument. A third gate in the same scope passed an unnecessary bound directory argument.

The reviewed amendment removes the second argument from all three calls in the captured scope. The live owner has since become directory-aware, and the live scope already passes `core.localDataDir` at each call. The live module also has an expanded hook signature. The digest below covers only the retained scope’s three call edits.

Repository-relative scope path

```text
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
```

| Retained cut | Before SHA-256 | After SHA-256 | After bytes |
|---|---|---|---:|
| `d50cda32054e` | `91fa4112a8efd5e9d2334921cd70284a72bb895254cb768a32432c838949a18d` | `2aabe4d0271626cb23f2d0edd2cc81f563ae5448e80824c1ff53606c11189a2c` | 87822 |

The [language-neutral witness](shell-browser-store-gate-fixture.json) covers the flag, directory and page-ownership decisions. TypeScript parses and compiles the actual scoped startup statement, import expression and Browser Store predicate in memory. An independent JavaScript VM reproduces both original errors and verifies the reviewed projection. It also checks live directory gating against the newer owner. Both tests passed in repo run `20261227T082328264Z-79312-nn4mh8`. Candidate Chromium verification is pending.
