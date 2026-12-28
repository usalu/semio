/** 🏪️ Marketplace chrome panel: the plugin and extension entries, the marketplace host api, the status labels, the marketplace tree and the Marketplace panel tab. */
import { Button, SharedBorderRow, type PanelTabNode, type TreeDataItem, type TreeDataSection, type TreePanelConfig, type UiLabel, singleTreeLeaf } from "@semio-tech/ui-react";
import { type PluginPanelStatus } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { shellLabel, shellTabIcon } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

//#region 🔖️os-chrome-panels
//#region MarketplacePanel
/** 🔌️ One registry entry as the marketplace wants to render it — `sourceId` and `canUninstall` come
 * straight from the shell's `PluginSource`/primary-plugin bookkeeping; `label`/`version` fall back to
 * the bare pluginId when a plugin hasn't loaded far enough to have a manifest yet (`"available"`). */
export type MarketplacePluginEntry = {
  readonly pluginId: string;
  readonly label: string;
  readonly version?: string;
  readonly status: PluginPanelStatus;
  readonly sourceId: string;
  readonly canUninstall: boolean;
};

/** 🧩️ One extension nested beneath the plugin identified by `extendsHost`. */
export type MarketplaceExtensionEntry = {
  readonly extensionId: string;
  readonly label: string;
  readonly version?: string;
  readonly extendsHost: string;
  readonly enabled: boolean;
  readonly status: PluginPanelStatus;
};

export type MarketplaceHostApi = {
  readonly plugins: readonly MarketplacePluginEntry[];
  readonly extensions: readonly MarketplaceExtensionEntry[];
  readonly installPlugin: (pluginId: string) => void;
  readonly uninstallPlugin: (pluginId: string) => void;
  readonly reloadPlugin: (pluginId: string) => void;
  readonly extensionManagement?: Readonly<{
    installFromUrl(sourceUri: string): void;
    installFromFile(file: File): void;
    remove(extensionId: string): void;
  }>;
  readonly setExtensionEnabled: (extensionId: string, enabled: boolean) => void;
};

export const FRAMEWORK_MARKETPLACE_TAB_ID = "framework.marketplace";

/** 🧩️ A tag group and its current member states. */
export type PluginGroupEntry = { readonly tag: string; readonly members: readonly { readonly pluginId: string; readonly status: PluginPanelStatus }[] };
export type PluginGroupResult = { readonly tag: string; readonly completed: number; readonly total: number; readonly outcome: "complete" | "failed" | "refused" | "cancelled"; readonly pluginId?: string; readonly blocked: readonly string[] };

function pluginGroupResultText(result: PluginGroupResult): string {
  const incomplete = result.outcome === "refused" || result.blocked.length > 0;
  const label = shellLabel(result.outcome === "cancelled" ? "ui.plugins.groupCancelled"
    : result.outcome === "failed" ? "ui.plugins.groupFailed"
    : !incomplete ? "ui.plugins.groupComplete"
    : result.completed === 0 ? "ui.plugins.groupRefused" : "ui.plugins.groupPartial");
  return `${label} · ${result.completed} / ${result.total}${result.pluginId ? ` · ${result.pluginId}` : ""}${result.blocked.length ? ` · ${result.blocked.join(", ")}` : ""}`;
}

/** 🧩️ Displays live plugin groups inside settings. */
export function createPluginGroupsPanelTab(groups: readonly PluginGroupEntry[], change: (tag: string, action: "load" | "unload" | "reload") => void, progress: { readonly tag: string; readonly completed: number; readonly total: number } | null, cancel: () => void, result: PluginGroupResult | null, discovery?: { readonly state: "loading" | "failed" | "complete" | "cancelled" | null; readonly refresh: () => void; readonly cancel: () => void }): PanelTabNode {
  const operation = progress ?? result;
  const missingGroup = operation && !groups.some(group => group.tag === operation.tag) ? operation : null;
  const visibleGroups = missingGroup ? [...groups, { tag: missingGroup.tag, members: [] }] : groups;
  const discoveryLabel = discovery?.state === "loading" ? shellLabel("ui.plugins.refreshingGroups") : discovery?.state === "failed" ? shellLabel("ui.plugins.refreshGroupsFailed") : discovery?.state === "complete" ? shellLabel("ui.plugins.refreshGroupsComplete") : discovery?.state === "cancelled" ? shellLabel("ui.plugins.groupCancelled") : shellLabel("ui.plugins.refreshGroups");
  const discoveryId = "framework.plugin-groups.controls.discovery";
  const discoverySections: TreeDataSection[] = discovery ? [{
    id: discoveryId,
    items: [{
      id: `${discoveryId}.refresh`, label: discoveryLabel, loading: discovery.state === "loading",
      control: <SharedBorderRow className="shrink-0">
        <span className="sr-only" role="status" aria-live="polite">{discovery.state ? discoveryLabel : ""}</span>
        {discovery.state === "loading"
          ? <Button icon="x" id={`${discoveryId}.cancel`} text={shellLabel("ui.plugins.cancelGroup")} onClick={discovery.cancel} />
          : <Button icon="rotate-ccw" id={`${discoveryId}.action`} text={shellLabel("ui.plugins.refreshGroups")} onClick={discovery.refresh} />}
      </SharedBorderRow>,
    }],
  }] : [];
  return singleTreeLeaf({
    id: "framework.plugin-groups",
    icon: shellTabIcon("puzzle"),
    name: shellLabel("ui.plugins.groups"),
    order: 20,
    tree: { resolveTree: () => ({ sections: [...discoverySections, ...visibleGroups.map(group => {
      const current = progress?.tag === group.tag ? progress : null;
      const settled = result?.tag === group.tag ? pluginGroupResultText(result) : null;
      const withdrawn = missingGroup?.tag === group.tag;
      const name = (label: string) => `${label} · ${group.tag}`;
      const announcement = current
        ? shellLabel("ui.plugins.groupProgress", { tag: group.tag, completed: current.completed, total: current.total })
        : settled ? `${group.tag} · ${settled}` : "";
      const cancelLabel = shellLabel("ui.plugins.cancelGroup");
      const loadLabel = shellLabel("ui.plugins.loadGroup");
      const reloadLabel = shellLabel("ui.plugins.action.reload");
      const unloadLabel = shellLabel("ui.plugins.unloadGroup");
      const prefix = `framework.plugin-groups.${group.tag}`;
      return {
        id: prefix,
        label: group.tag,
        defaultOpen: true,
        items: [{
          id: `${prefix}.actions`,
          label: current ? `${current.completed} / ${current.total}` : withdrawn && settled ? settled : `${group.members.filter(member => member.status === "loaded").length} / ${group.members.length}`,
          loading: current !== null || group.members.some(member => member.status === "installing" || member.status === "reloading"),
          control: <SharedBorderRow className="shrink-0">
            <span className="sr-only" role="status" aria-live="polite" aria-atomic="true">{announcement}</span>
            {current ? <Button icon="x" id={`${prefix}.cancel`} text={cancelLabel} aria-label={name(cancelLabel)} onClick={cancel} /> : withdrawn ? null : <>
              <Button icon="download" id={`${prefix}.load`} text={loadLabel} aria-label={name(loadLabel)} disabled={progress !== null} onClick={() => change(group.tag, "load")} />
              <Button icon="rotate-ccw" id={`${prefix}.reload`} text={reloadLabel} aria-label={name(reloadLabel)} disabled={progress !== null} onClick={() => change(group.tag, "reload")} />
              <Button icon="trash-2" id={`${prefix}.unload`} text={unloadLabel} aria-label={name(unloadLabel)} disabled={progress !== null} onClick={() => change(group.tag, "unload")} />
            </>}
          </SharedBorderRow>,
        }, ...(settled && !withdrawn ? [{ id: `${prefix}.result`, label: settled }] : []),
        ...group.members.map(member => ({ id: `${prefix}.member.${member.pluginId}`, label: `${member.pluginId} · ${pluginStatusLabel(member.status)}` }))],
      };
    })] }) },
  });
}

function pluginStatusLabel(status: PluginPanelStatus): UiLabel {
  if (status === "available") return shellLabel("ui.plugins.status.available");
  if (status === "installing") return shellLabel("ui.plugins.status.installing");
  if (status === "loaded") return shellLabel("ui.plugins.status.loaded");
  if (status === "failed") return shellLabel("ui.plugins.status.failed");
  return shellLabel("ui.plugins.status.reloading");
}

type AppExtensionsHost = Pick<MarketplaceHostApi, "extensions" | "setExtensionEnabled"> & { readonly extensionManagement?: Pick<NonNullable<MarketplaceHostApi["extensionManagement"]>, "remove"> };

export function createAppExtensionsPanelTab(pluginId: string | undefined, host: AppExtensionsHost): PanelTabNode | null {
  const extensions = host.extensions.filter(entry => entry.extendsHost === pluginId);
  if (!extensions.length) return null;
  const items = extensions.sort((left, right) => left.extensionId.localeCompare(right.extensionId)).map(entry => marketplaceExtensionItem(entry, host));
  return singleTreeLeaf({
    id: "framework.extensions",
    icon: shellTabIcon("puzzle"),
    name: shellLabel("ui.plugins.extensions"),
    order: 1,
    tree: { resolveTree: () => ({ sections: [{ id: "framework.extensions.list", items }] }) },
  });
}

function marketplaceExtensionItem(entry: MarketplaceExtensionEntry, host: AppExtensionsHost): TreeDataItem {
  const { extensionManagement } = host;
  return {
    id: `framework.marketplace.plugin.${entry.extendsHost}.extension.${entry.extensionId}`,
    label: `${entry.label}${entry.version ? ` · ${entry.version}` : ""} · ${entry.enabled ? shellLabel("ui.plugins.extension.enabled") : shellLabel("ui.plugins.extension.disabled")}`,
    loading: entry.status === "installing" || entry.status === "reloading",
    control: (
      <SharedBorderRow className="shrink-0">
        <Button icon={entry.enabled ? "eye-off" : "eye"}
          id={`framework.marketplace.extension.${entry.extensionId}.enable`}
          text={entry.enabled ? shellLabel("ui.plugins.extension.disable") : shellLabel("ui.plugins.extension.enable")}
          disabled={entry.status !== "loaded" && entry.status !== "available"}
          onClick={() => host.setExtensionEnabled(entry.extensionId, !entry.enabled)}
        />
        {extensionManagement && <Button icon="trash-2"
          id={`framework.marketplace.extension.${entry.extensionId}.uninstall`}
          text={shellLabel("ui.plugins.action.uninstall")}
          disabled={entry.status === "installing" || entry.status === "reloading"}
          onClick={() => extensionManagement.remove(entry.extensionId)}
        />}
      </SharedBorderRow>
    ),
  };
}

function marketplacePluginItem(entry: MarketplacePluginEntry, extensions: readonly MarketplaceExtensionEntry[], host: MarketplaceHostApi): TreeDataItem {
  return {
    id: `framework.marketplace.plugin.${entry.pluginId}`,
    label: `${entry.label}${entry.version ? ` · ${entry.version}` : ""} · ${pluginStatusLabel(entry.status)}`,
    loading: entry.status === "installing" || entry.status === "reloading",
    defaultOpen: extensions.length > 0,
    ...(extensions.length > 0 ? { items: extensions.map((extension) => marketplaceExtensionItem(extension, host)) } : {}),
    control:
      entry.status === "available" || entry.status === "failed" ? (
        <Button icon="download" id={`framework.marketplace.plugin.${entry.pluginId}.install`} text={shellLabel("ui.plugins.action.install")} onClick={() => host.installPlugin(entry.pluginId)} />
      ) : (
        <SharedBorderRow className="shrink-0">
          <Button icon="rotate-ccw"
            id={`framework.marketplace.plugin.${entry.pluginId}.reload`}
            text={shellLabel("ui.plugins.action.reload")}
            disabled={entry.status !== "loaded"}
            onClick={() => host.reloadPlugin(entry.pluginId)}
          />
          <Button icon="trash-2"
            id={`framework.marketplace.plugin.${entry.pluginId}.uninstall`}
            text={shellLabel("ui.plugins.action.uninstall")}
            disabled={!entry.canUninstall || entry.status !== "loaded"}
            onClick={() => host.uninstallPlugin(entry.pluginId)}
          />
        </SharedBorderRow>
      ),
  };
}

function buildMarketplaceTree(host: MarketplaceHostApi): TreePanelConfig {
  const extensionsByHost = new Map<string, MarketplaceExtensionEntry[]>();
  for (const entry of host.extensions) {
    const list = extensionsByHost.get(entry.extendsHost) ?? [];
    list.push(entry);
    extensionsByHost.set(entry.extendsHost, list);
  }
  for (const entries of extensionsByHost.values()) entries.sort((left, right) => left.extensionId.localeCompare(right.extensionId));

  const bySource = new Map<string, MarketplacePluginEntry[]>();
  for (const entry of host.plugins) {
    const list = bySource.get(entry.sourceId) ?? [];
    list.push(entry);
    bySource.set(entry.sourceId, list);
  }
  const listedPluginIds = new Set(host.plugins.map((entry) => entry.pluginId));
  const { extensionManagement } = host;
  const sections: TreeDataSection[] = [
    ...(extensionManagement ? [{
      id: "framework.marketplace.extensions.install",
      label: shellLabel("ui.plugins.extension.install"),
      defaultOpen: true,
      items: [
        {
          id: "framework.marketplace.extensions.install.url",
          label: shellLabel("ui.plugins.extension.fromUrl"),
          control: (
            <Button icon="download"
              id="framework.marketplace.extensions.install.url"
              text={shellLabel("ui.plugins.extension.installFromUrl")}
              onClick={() => {
                const sourceUri = typeof window !== "undefined" ? window.prompt(String(shellLabel("ui.plugins.extension.urlPrompt"))) : null;
                if (sourceUri?.trim()) extensionManagement.installFromUrl(sourceUri.trim());
              }}
            />
          ),
        },
        {
          id: "framework.marketplace.extensions.install.file",
          label: shellLabel("ui.plugins.extension.fromFile"),
          control: (
            <label className="inline-flex cursor-pointer">
              <input
                id="framework.marketplace.extensions.install.file"
                type="file"
                accept=".sxt,.semio,application/octet-stream"
                className="sr-only"
                onChange={(event) => {
                  const file = event.target.files?.[0];
                  if (file) extensionManagement.installFromFile(file);
                  event.target.value = "";
                }}
              />
              <Button icon="download" id="framework.marketplace.extensions.install.file.trigger" text={shellLabel("ui.plugins.extension.installFromFile")} />
            </label>
          ),
        },
      ],
    }] : []),
    ...[...bySource.entries()]
      .sort(([left], [right]) => left.localeCompare(right))
      .map(([sourceId, entries]) => ({
        id: `framework.marketplace.source.${sourceId}`,
        label: `${shellLabel("ui.plugins.source")}: ${sourceId}`,
        defaultOpen: true,
        items: [...entries]
          .sort((left, right) => left.pluginId.localeCompare(right.pluginId))
          .map((entry) => marketplacePluginItem(entry, extensionsByHost.get(entry.pluginId) ?? [], host)),
      })),
    ...[...extensionsByHost.entries()]
      .filter(([hostId]) => !listedPluginIds.has(hostId))
      .sort(([left], [right]) => left.localeCompare(right))
      .map(([hostId, extensions]) => ({
        id: `framework.marketplace.missing-host.${hostId}`,
        label: hostId,
        defaultOpen: true,
        items: extensions.map((extension) => marketplaceExtensionItem(extension, host)),
      })),
  ];
  return { sections };
}

export function createFrameworkMarketplacePanelTab(getHost: () => MarketplaceHostApi | null): PanelTabNode {
  return singleTreeLeaf({
    id: FRAMEWORK_MARKETPLACE_TAB_ID,
    icon: shellTabIcon("store"),
    name: shellLabel("ui.plugins.marketplace"),
    order: 1,
    tree: {
      resolveTree: () => {
        const host = getHost();
        return host ? buildMarketplaceTree(host) : { sections: [{ id: "unavailable", items: [{ id: "unavailable", label: shellLabel("ui.plugins.marketplaceUnavailable") }] }] };
      },
    },
  });
}
//#endregion MarketplacePanel
//#endregion 🔖️os-chrome-panels
