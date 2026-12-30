/** 🎡️ The live shell of one pane, shared by every site built on the play landing. */
import { useUiEffect as useEffect, useUiMemo as useMemo, type FC, type ReactNode } from "@semio-tech/ui-react/runtime";
import { resolvePlaygroundBoot, type ShellLocale } from "@semio-tech/framework";
import { composeSpecificOsCatalogV1 } from "../../✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts";
import { FrameworkOsShell, resolveShellLocks, resolveShellDefaults, type ShellHostPortsV1 } from "@semio-tech/framework-renderer-react";
import { PUZZLE_BOARD_SESSION_FACTORIES } from "@semio-tech/puzzle-2d";
import { createFrameworkOsHostPortsV1 } from "@semio-tech/framework-os-dev/host-ports";
import { resolveShellScopeStorage } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔐️identity-binding/🟦️.ts";
import { followShellPreferencesV1, type ShellPagePreferences } from "./🔨️modules/🎛️shell-preferences/🟦️.ts";
import type { PlayPaneSpec } from "./🪧️brand.ts";
import type { GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";

/** 🪝️ The one set of ports every pane's shell reads: the page's composition root binds them once. */
const FRAMEWORK_OS_HOST_PORTS = createFrameworkOsHostPortsV1();

/** 🧰️ A preparation surface receives the same component selection as the mounted shell. */
export type PlayShellGateProps = Readonly<{
  variant: string;
  pluginIds: readonly string[];
  locale: ShellLocale;
  children: ReactNode;
}>;

/** 🎡️ One app's live shell on its own storage namespace; its own tour only while it is opened. */
export function PlayShell({ pane, opened, locale, onPreferences, hostPorts = FRAMEWORK_OS_HOST_PORTS, projection, gate: Gate }: { readonly pane: PlayPaneSpec; readonly opened: boolean; readonly locale: ShellLocale; readonly onPreferences?: (preferences: ShellPagePreferences) => void; readonly hostPorts?: ShellHostPortsV1; readonly projection?: GeneratedCatalogProjection; readonly gate?: FC<PlayShellGateProps> }) {
  const catalog = useMemo(() => composeSpecificOsCatalogV1(window.location.href, { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} }, undefined, projection).catalog, [projection]);
  const boot = useMemo(() => resolvePlaygroundBoot(catalog, pane.variant), [catalog, pane.variant]);
  const pluginIds = useMemo(() => boot.plugins.map(({ pluginId }) => pluginId), [boot]);
  const locks = useMemo(() => resolveShellLocks(pane.brand.locks), [pane.brand]);
  const defaults = useMemo(() => resolveShellDefaults(pane.brand, undefined), [pane.brand]);
  useEffect(() => (onPreferences ? followShellPreferencesV1(resolveShellScopeStorage(pane.brand.ephemeral === true, pane.id), onPreferences) : undefined), [pane, onPreferences]);
  const shell = (
    <FrameworkOsShell catalog={catalog}
      initialLocale={locale}
      pluginFilter={pane.variant}
      plugins={boot.plugins}
      surfaceSessionFactories={PUZZLE_BOARD_SESSION_FACTORIES}
      hostPorts={hostPorts}
      appId={boot.defaultAppId}
      locks={locks}
      defaults={defaults}
      brand={pane.brand}
      shellId={pane.id}
      storageNamespace={pane.id}
      suppressAutoIntroduction={!opened}
    />
  );
  return Gate ? <Gate variant={pane.variant} pluginIds={pluginIds} locale={locale}>{shell}</Gate> : shell;
}
