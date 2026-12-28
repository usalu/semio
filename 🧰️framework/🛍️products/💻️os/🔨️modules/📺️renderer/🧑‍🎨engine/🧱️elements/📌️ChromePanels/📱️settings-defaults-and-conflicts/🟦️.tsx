/** 📱️ Settings chrome panel, Default apps and Conflicts tabs: the default app row codec and tree, and the conflict resolution tree. */
import { Button, formatKeybindingShortcut, uiDataLabel, SharedBorderRow, SharedBorderRowCell, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, sharedBorderlessBoxProps, type TreePanelConfig } from "@semio-tech/ui-react";
import { type AppRef, type AppRole, type ArtifactDialect, dialectCoordinate, type Conflict, type ConflictResolution } from "@semio-tech/framework";
import { type ReactElement } from "../../⚛️react-port/🟦️.ts";
import { type OpenWithEntry } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import type { ClaimedChordV1 } from "../⌨️settings-keybindings/🟦️.tsx";
import { ConflictDiffPreview, conflictDiffText } from "../../🔺️DiffViewHost/🟦️.tsx";
import { defaultAppsSettingsTabText, noneOptionText, openArtifactWithText, setAsDefaultText, shellLabel, surfaceRoleChipText } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

//#region 🔖️os-chrome-panels
//#region SettingsPanel
//#region 🔖️DefaultAppsPanel
/** 👁️✏️ One `AppRef` option in a default-apps `Select` — `"none"` clears the pin. */
export const DEFAULT_APP_NONE_VALUE = "none";

export function encodeDefaultAppValue(app: AppRef): string {
  return `${app.pluginId} ${app.appId}`;
}

function decodeDefaultAppValue(value: string): AppRef | null {
  if (value === DEFAULT_APP_NONE_VALUE) return null;
  const separator = value.indexOf(" ");
  if (separator < 0) return null;
  return { pluginId: value.slice(0, separator), appId: value.slice(separator + 1) };
}

/** 👁️✏️ One dialect's viewer/editor `AppRouter` options for the `SettingsDefaultApps` table — built by
 * `ShellHost` from `AppRouter.entriesFor` + `OpeningPreferences`, one row per role per dialect. */
export type DefaultAppRow = {
  readonly dialect: ArtifactDialect;
  readonly role: AppRole;
  readonly options: readonly { readonly value: string; readonly label: string }[];
  readonly value: string;
};

/** 📂️ The current document's "Open with…" surface: its dialect, the viewer/editor `AppRouter` entries, the role to expand first and the opener. */
export type OpenWithHostApi = {
  readonly dialect: ArtifactDialect;
  readonly entries: Readonly<Record<AppRole, readonly OpenWithEntry[]>>;
  readonly focusRole: AppRole | null;
  readonly open: (app: AppRef, role: AppRole) => void;
};

export type DefaultAppsHostApi = {
  readonly openWith?: OpenWithHostApi;
  readonly rows: readonly DefaultAppRow[];
  readonly locale: string;
  readonly setDefault: (dialect: ArtifactDialect, role: AppRole, app: AppRef) => void;
  readonly clearDefault: (dialect: ArtifactDialect, role: AppRole) => void;
};

/** 🌟️ The Open-with "Set as default" control: a fixed accessible name whose state lives only in `aria-pressed`; the star glyph is decorative. */
export function DefaultAppToggle(props: Readonly<{ isDefault: boolean; label: string; onToggle(): void }>): ReactElement {
  return (
    <button {...sharedBorderlessBoxProps}
      type="button"
      aria-pressed={props.isDefault}
      onClick={(event) => {
        event.stopPropagation();
        props.onToggle();
      }}
    >
      <span aria-hidden="true">{props.isDefault ? "★" : "☆"}</span> {props.label}
    </button>
  );
}

/** 📂️ One "Open with…" section per non-empty role of the current document — the same section for every app, whether or not it declares an artifact panel tab. */
export function buildOpenWithSections(host: DefaultAppsHostApi): NonNullable<TreePanelConfig["sections"]> {
  const openWith = host.openWith;
  if (!openWith) return [];
  return (["viewer", "editor"] as const).filter((role) => openWith.entries[role].length > 0).map((role) => ({
    id: `artifact.openWith.${role}`,
    label: `${openArtifactWithText(host.locale)} — ${surfaceRoleChipText(role, host.locale)}`,
    defaultOpen: openWith.focusRole == null || openWith.focusRole === role,
    items: openWith.entries[role].map((entry) => ({
      id: `artifact.openWith.${role}.${entry.app.pluginId}.${entry.app.appId}`,
      label: entry.current ? `${entry.pluginLabel} ✓` : entry.pluginLabel,
      onClick: entry.current ? undefined : () => openWith.open(entry.app, role),
      control: (
        <DefaultAppToggle
          isDefault={entry.isDefault}
          label={setAsDefaultText(host.locale)}
          onToggle={() => {
            if (entry.isDefault) host.clearDefault(openWith.dialect, role);
            else host.setDefault(openWith.dialect, role, entry.app);
          }}
        />
      ),
    })),
  }));
}

export function buildSettingsDefaultAppsTree(host: DefaultAppsHostApi): TreePanelConfig {
  const openWithSections = buildOpenWithSections(host);
  if (host.rows.length === 0 && openWithSections.length === 0) {
    return { sections: [{ id: "framework.settings.defaultApps.empty", items: [{ id: "framework.settings.defaultApps.empty.row", label: shellLabel("ui.settings.unavailable") }] }] };
  }
  return {
    sections: [
      ...openWithSections,
      ...(host.rows.length === 0 ? [] : [
      {
        id: "framework.settings.defaultApps.table",
        label: defaultAppsSettingsTabText(host.locale),
        defaultOpen: true,
        items: host.rows.map((row) => {
          const rowId = `framework.settings.defaultApps.${dialectCoordinate(row.dialect)}.${row.role}`;
          return {
            id: rowId,
            label: `${dialectCoordinate(row.dialect)} — ${surfaceRoleChipText(row.role, host.locale)}`,
            control: (
              <Select id={rowId}
                value={row.value}
                onValueChange={(value) => {
                  if (value === DEFAULT_APP_NONE_VALUE) {
                    host.clearDefault(row.dialect, row.role);
                    return;
                  }
                  const app = decodeDefaultAppValue(value);
                  if (app) host.setDefault(row.dialect, row.role, app);
                }}
              >
                <SelectTrigger id={rowId} className="h-small w-48" size="sm">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={DEFAULT_APP_NONE_VALUE}>{noneOptionText(host.locale)}</SelectItem>
                  {row.options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            ),
          };
        }),
      },
      ]),
    ],
  };
}

//#endregion 🔖️DefaultAppsPanel
//#region 🔖️ConflictsPanel
/** ⚖️ `📌️ChromePanels`' read/write surface for the Conflicts settings tab (contract freeze §C5/§C9) —
 * `ShellHost` builds `conflicts` from `🐚️Shell`'s `selectOpenConflicts`, `messageText`/`kindLabel`
 * localize a `Conflict`'s own `ConflictKind`/`MutationMessage`s (never parsed from `message` prose).
 * `onSelect` drives the `🔺️DiffViewHost`-backed preview for the currently expanded conflict. */
export type ConflictsHostApi = {
  readonly conflicts: readonly Conflict[];
  readonly locale: string;
  readonly selectedConflictId: string | null;
  readonly kindLabel: (conflict: Conflict) => string;
  readonly messageText: (conflict: Conflict) => string;
  readonly onSelect: (conflictId: string) => void;
  readonly onResolve: (conflictId: string, resolution: ConflictResolution) => void;
  /** ⚖️ Current-document text for the `🔺️DiffViewHost`-backed "incoming vs current" preview (see
   * `conflictDiffText`) — `""` when no synchronous document snapshot is in hand. */
  readonly currentDocumentText: string;
};

export function buildConflictsTree(host: ConflictsHostApi, shortcuts: readonly ClaimedChordV1[] = []): TreePanelConfig {
  if (host.conflicts.length === 0 && shortcuts.length === 0) {
    return { sections: [{ id: "framework.settings.conflicts.empty", items: [{ id: "framework.settings.conflicts.empty.row", label: shellLabel("ui.conflict.none") }] }] };
  }
  return {
    sections: [
      ...(shortcuts.length === 0 ? [] : [{
        id: "framework.settings.conflicts.shortcuts",
        label: shellLabel("ui.settings.tab.keybindings"),
        defaultOpen: true,
        items: shortcuts.map(({ chord, names }) => ({ id: `framework.settings.conflicts.shortcuts.${chord}`, label: uiDataLabel(`${formatKeybindingShortcut(chord)}: ${names.join(", ")}`) })),
      }]),
      ...(host.conflicts.length === 0 ? [] : [{
        id: "framework.settings.conflicts.table",
        label: shellLabel("ui.conflict.panel"),
        defaultOpen: true,
        items: host.conflicts.map((conflict) => {
          const rowId = `framework.settings.conflicts.${conflict.id}`;
          const selected = conflict.id === host.selectedConflictId;
          const diff = selected ? conflictDiffText(conflict, host.currentDocumentText) : null;
          return {
            id: rowId,
            label: `${host.kindLabel(conflict)} — ${host.messageText(conflict)}`,
            onClick: () => host.onSelect(conflict.id),
            control: (
              <SharedBorderRow orientation="vertical" className="max-w-96">
                <SharedBorderRow framed={false}>
                  <Button icon="check" id={`${rowId}.accept`} text={shellLabel("ui.conflict.accept")} onClick={() => host.onResolve(conflict.id, "accept")} />
                  <Button icon="x" id={`${rowId}.discard`} text={shellLabel("ui.conflict.discard")} onClick={() => host.onResolve(conflict.id, "discard")} />
                </SharedBorderRow>
                {diff ? (
                  <SharedBorderRowCell className="max-h-40 items-stretch overflow-auto p-0">
                    <ConflictDiffPreview before={diff.before} after={diff.after} />
                  </SharedBorderRowCell>
                ) : null}
              </SharedBorderRow>
            ),
          };
        }),
      }]),
    ],
  };
}
//#endregion 🔖️ConflictsPanel
//#endregion SettingsPanel
//#endregion 🔖️os-chrome-panels
