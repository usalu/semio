import * as React from "react";
import { createRoot } from "react-dom/client";
import { Navbar, NavbarExampleSelect, UiI18nProvider, UiMobileProvider, createShellI18nInstance } from "@semio-tech/ui-react";
import { useBrandState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx";
import { useScopeState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
function Fixture({ mobile, name }: {mobile:boolean; name:string}) {
 const [role, setRole] = React.useState<"editor" | "viewer">("editor");
 const artifactKind = name === "PDF" ? "s.pdf.document" : "s.draw.drawing";
 const dialect = { artifactKind, standard: "1", subset: "*" };
 const apps = {
   editor: { id: `${artifactKind}@1/*#editor`, role: "editor", label: "Editor", dialect, breadcrumb: ["semio", name], windowKinds: [], modes: [{ id: "edit", iconId: "file", label: "Edit" }] },
   viewer: { id: `${artifactKind}@1/*#viewer`, role: "viewer", label: "Viewer", dialect, breadcrumb: ["semio", name], windowKinds: [], modes: [{ id: "view", iconId: "file", label: "View" }] },
 };
 const app = apps[role];
 const session = { app, pluginId: artifactKind, viewState: { activeModeId: app.modes[0]!.id } };
 const { roleSwitcherElement } = useScopeState({
   core: {
     mobile, hostMode: true, session, focusedApp: app, locks: {},
     focusedProgram: { pluginId: artifactKind, appId: app.id, spawnedId: null },
     loadedPlugins: [{ handle: { pluginId: artifactKind }, manifest: { pluginId: artifactKind, apps: Object.values(apps), examples: [] } }],
     appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiLocale: "en", uiTerminology: "default",
     exampleOptionsRef: { current: [] }, openDocumentSessionsRef: { current: new Map() },
     controlKeybindings: new Map(), localPrograms: [], osCommands: [],
     artifactCreationChoiceRevisionRef: { current: undefined },
     switchToSessionRole: async (nextRole: "editor" | "viewer") => setRole(nextRole),
   } as unknown as Parameters<typeof useScopeState>[0]["core"],
 });
 const exampleOptions = [{id:"demo",label:"Demo",icon:"file"}] as const;
 const { navbarItems } = useBrandState({
   core: {
     mobile, mobilePanelTabs: [], hostMode: true, session, focusedApp: app, defaults: {}, locks: {},
     appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiLocale: "en", uiTerminology: "default",
     dock: { anchors: { "top-left": [], "top-middle": [], "top-right": [] } },
     panels: { "top-left": { visible: false }, "top-middle": { visible: false }, "top-right": { visible: false } },
     panelActivePaths: {}, exampleOptions, dispatch: () => {},
     exampleSelectElement: <NavbarExampleSelect id="fixture.example" value="demo" options={exampleOptions} onValueChange={() => {}} />,
     roleSwitcherElement,
   } as unknown as Parameters<typeof useBrandState>[0]["core"],
 });
 return <Navbar items={navbarItems} showFullscreenToggle={false}/>;
}
export function show(name: string) {
  const mobile = innerWidth < 768;
  document.getElementById("root")!.style.display = "none";
  const host = document.createElement("div");
  host.setAttribute("data-navbar-fixture", "");
  document.body.append(host);
  createRoot(host).render(
    <UiI18nProvider instance={createShellI18nInstance("en")}>
      <UiMobileProvider mobile={mobile}><Fixture mobile={mobile} name={name} /></UiMobileProvider>
    </UiI18nProvider>,
  );
}
