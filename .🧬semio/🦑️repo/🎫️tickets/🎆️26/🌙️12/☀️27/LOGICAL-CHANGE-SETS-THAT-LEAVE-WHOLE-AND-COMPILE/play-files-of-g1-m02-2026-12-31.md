# 🎡️ Play: what g1-m02's unsent versions hold, against live and the release-folder stage

Read 31 December, 14:00, from the hub's copy of g1-m02 (30 December, 17:01); newer edits there are not in it. Nothing was asked of g1-m02.

**Not overtaken.** g1-m02 wrote on top of live's present versions (28 and 30 December; live's last change 18 to 26 December). No journal knows its texts. They belong to a larger piece of work: 230 play files in the copy, 210 of them new for live, most below `🔨️modules/🌀️procedural-site`.

| File | g1-m02 only / live only (lines) | Needs what live lacks | Joining it with the stage | Text secured as |
|---|---|---|---|---|
| `🔨️modules/📦️site/📄pages/🟦️.ts` | 12 / 6 | `🧮️file-digest`, `🧩️verification` | 2 conflicts | 58e58a9c3af7 |
| `🏗️builder/🌐️vite/🟦️.ts` | 60 / 21 | `storage.ts`, seven modules or files of `🌀️procedural-site`, `🧭️omission/🔌️vite`, two names | 1 conflict | f364f27d5c61 |
| `🟦️.tsx` | 6 / 32 | a `PlayShell` that takes `ownsPage`; live's `⚛️play-shell.tsx` exists but does not | 2 conflicts | 72a13bfacb15 |
| `🧪️tests/🕸️release-job-graph/🟦️.ts` | 5 / 8 | `pass-aggregation.ts` | 1 conflict | 9c9c15d4c749 |
| `🧪️tests/🕸️release-job-graph/🔣️.json` | 8 / 3 | – | none | 2a4f832e660e |

Secured in `~/.local/share/semio/overwritten-texts`; the rest of the work lies in `m02-unsent.sqlite`.

## Lines that can be carried today

Only in `📄pages/🟦️.ts`, `playModuleCatalogFindingsV1`; they need nothing live lacks:

- after the version check: `if (findings.length) return findings;`
- the published receipt must agree in **every** claim and name the same plugin; live compares three of six:

```ts
    const claims = Object.keys(module.receipt) as (keyof PlayModuleBindingV1["receipt"])[];
    if (!receipt || receipt.pluginId !== module.pluginId || claims.some(field => receipt[field] !== module.receipt[field])) {
      findings.push(`${module.pluginId}: published receipt is not the bound receipt`);
    }
```

## Conflicts when g1-m02's work comes later

- `📄pages`: the import line, and the head of `playModuleCatalogFindingsV1` (g1-m02 adds `expectedIds`, the stage takes the folder of the release).
- `🌐️vite`: `worker` and `define`; the stage's `playPageOrigins(PLAY_HOST, PLAY_RELEASE_PLACEHOLDER)` has to go into g1-m02's longer line.
- `🟦️.tsx`: the import line, and the stage's check for a missing release, which has to stand before g1-m02's `<PlayShell …>`.

## Corrected and added, 14:10

- `⚛️play-shell.tsx` **is** on live (play-on-the-fleet found it; I had taken it for missing without looking). g1-m02 has another text of it: it takes `ownsPage`, brings portable and saved checks into the host ports, and lacks live's `projection` and `gate`. So `🟦️.tsx` of g1-m02 cannot simply be put over live's shell. On live only `🔨️modules/🎛️shell-preferences/🟦️.ts` names the file; `🟦️.tsx` does not use it.
- **The two lines that must survive** a later join: `playPageOrigins(PLAY_HOST, PLAY_RELEASE_PLACEHOLDER)` in the Vite configuration, and the check for a missing release before the shell is shown.
- **What the "procedural site" is:** a site of its own, `procedural.semio-tech.com`, with two editors, Procedural 2D and Procedural 3D. It is built from the play folder when `SEMIO_TECH_PLAY_SITE` is `procedural`. 176 files, written 24 to 29 December. Of the other play files, some belong to a further site, "programming". Whether either belongs to the present release is not written there.
