import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { ShellSiteNavigation, ShellSiteRecovery } from "../🟦️.tsx";
import cases from "./navigation.json";

const i18n = vi.hoisted(() => ({ language: "" }));
vi.mock("@semio-tech/ui-react", async importOriginal => ({
  ...await importOriginal<typeof import("@semio-tech/ui-react")>(),
  useUiTranslation: () => ({ i18n }),
}));
afterEach(cleanup);

const title = { en: "Site", de: "Seite" };
const home = { en: "Home", de: "Start" };
const navigation = {
  title, label: title, home: { href: "/home", name: home },
  recovery: { title, message: title, reload: {en:"Reload", de:"Neu laden"}, back: home },
  editors: Array.from({length: 12}, (_, i) => ({href:"/page/"+i,name:{en:"Editor "+i,de:"Editor "+i},purpose:title,current:i===0})),
};

it.each(cases)("groups and scrolls the site editors and recovery options in $language", async row => {
  i18n.language = row.language;
  const view = render(<ShellSiteNavigation navigation={navigation} />);
  expect(view.getByRole("link", {name:row.home}).closest("[data-shared-border-cells]")).toBeTruthy();
  fireEvent.click(view.getByRole("button"));
  await waitFor(() => expect(view.getByRole("link", {name:"Editor 11"}).closest('[data-shared-border-scroll="vertical"]')).toBeTruthy());
  expect(view.getByRole("link", {name:"Editor 0"}).getAttribute("aria-current")).toBe("page");
  view.rerender(<ShellSiteRecovery navigation={navigation} pluginId="sample" />);
  expect(view.getByRole("button", {name:row.reload}).closest("[data-shared-border-cells]")?.contains(view.getByRole("link"))).toBe(true);
  view.rerender(<ShellSiteNavigation navigation={{ ...navigation, editors:navigation.editors.slice(0,1) }} />);
  expect(view.queryByRole("navigation")).toBeNull();
});
