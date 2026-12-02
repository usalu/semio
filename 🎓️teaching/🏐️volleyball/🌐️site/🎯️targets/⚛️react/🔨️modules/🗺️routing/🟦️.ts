/** 🗺️ The address of the site: hash routes that deep-link every page and carry the shareable state of the simulator (setup, view, decisions) in the query.
 *
 * `#/simulator?d=indoor&n=w&r=OH1&s=3&sv=0&v=top&l=3d&log=u....k` records the discipline, net height, role, start rotation, serving side, view, layout and rally decisions in order. Other reader preferences are in `💾️persistence`.
 *
 * @see ../💾️persistence/🟦️.ts — the persisted local-only state
 * @see https://developer.mozilla.org/docs/Web/API/Window/hashchange_event — address changes
 */
import { useCallback, useSyncExternalStore } from "react";
import { CHOICES_CODEC, type Discipline, type RallyChoices, type RoleId, type Setup } from "../🔌️library/🟦️.ts";
import { VIEWS, sanitizeSetup, type Layout, type ViewId } from "../💾️persistence/🟦️.ts";

/** 📄️ The pages of the site. */
export type Route =
  | { readonly page: "home" }
  | { readonly page: "simulator" }
  | { readonly page: "systems"; readonly discipline?: Discipline }
  | { readonly page: "techniques" }
  | { readonly page: "technique"; readonly id: string }
  | { readonly page: "rules"; readonly discipline?: Discipline; readonly id?: string }
  | { readonly page: "lessons"; readonly id?: string }
  | { readonly page: "glossary"; readonly term?: string }
  | { readonly page: "settings" };

/** 🔖️ The page names, in navigation order. */
export const PAGES = ["home", "simulator", "systems", "techniques", "rules", "lessons", "glossary", "settings"] as const;

/** 🧾️ The shareable state of the simulator page. */
export type SimulatorQuery = { readonly setup: Setup | null; readonly view?: ViewId; readonly layout?: Layout; readonly commands: readonly RallyChoices[] };

const DISCIPLINES: readonly Discipline[] = ["indoor", "beach"];
const LAYOUTS: readonly Layout[] = ["auto", "3d", "2d", "split"];

function discipline(value: string | null): Discipline | undefined {
  return DISCIPLINES.find((candidate) => candidate === value);
}

/** 🧭️ The route and query of an address hash; an unknown hash is the home page. */
export function parseAddress(hash: string): { readonly route: Route; readonly params: URLSearchParams } {
  const [path = "", query = ""] = hash.replace(/^#/u, "").split("?");
  const params = new URLSearchParams(query);
  const [page, id] = path.split("/").filter((part) => part !== "").map((part) => {
    try { return decodeURIComponent(part); } catch { return part; }
  });
  switch (page) {
    case "simulator": return { route: { page: "simulator" }, params };
    case "systems": { const d = discipline(id ?? params.get("d")); return { route: d === undefined ? { page: "systems" } : { page: "systems", discipline: d }, params }; }
    case "techniques": return { route: id === undefined ? { page: "techniques" } : { page: "technique", id }, params };
    case "rules": { const d = discipline(id ?? params.get("d")); const rule = params.get("rule") ?? undefined; return { route: { page: "rules", ...(d === undefined ? {} : { discipline: d }), ...(rule === undefined ? {} : { id: rule }) }, params }; }
    case "lessons": return { route: id === undefined ? { page: "lessons" } : { page: "lessons", id }, params };
    case "glossary": return { route: id === undefined ? { page: "glossary" } : { page: "glossary", term: id }, params };
    case "settings": return { route: { page: "settings" }, params };
    default: return { route: { page: "home" }, params };
  }
}

/** 🔗️ The path of a route, as a hash. */
export function routePath(route: Route): string {
  switch (route.page) {
    case "home": return "#/";
    case "technique": return `#/techniques/${encodeURIComponent(route.id)}`;
    case "systems": return route.discipline === undefined ? "#/systems" : `#/systems/${route.discipline}`;
    case "rules": return `#/rules${route.discipline === undefined ? "" : `/${route.discipline}`}${route.id === undefined ? "" : `?rule=${encodeURIComponent(route.id)}`}`;
    case "lessons": return route.id === undefined ? "#/lessons" : `#/lessons/${encodeURIComponent(route.id)}`;
    case "glossary": return route.term === undefined ? "#/glossary" : `#/glossary/${encodeURIComponent(route.term)}`;
    default: return `#/${route.page}`;
  }
}

/** 🔗️ The hash of the simulator page for a session: the setup, the view, the layout and the decisions. */
export function simulatorHash(query: SimulatorQuery): string {
  const params = new URLSearchParams();
  const { setup } = query;
  if (setup !== null) {
    params.set("d", setup.discipline);
    if (setup.net !== null) params.set("n", setup.net === "men" ? "m" : "w");
    params.set("r", setup.role);
    params.set("s", String(setup.rotation));
    params.set("sv", setup.serving ? "1" : "0");
    if (setup.bestOf !== 1) params.set("b", String(setup.bestOf));
  }
  if (query.view !== undefined) params.set("v", query.view);
  if (query.layout !== undefined) params.set("l", query.layout);
  if (query.commands.length > 0) params.set("log", query.commands.map((command) => CHOICES_CODEC.encode(command)).join("~"));
  const text = params.toString();
  return `#/simulator${text === "" ? "" : `?${text}`}`;
}

/** 🧭️ The shareable simulator state of an address; `setup` is null unless the address carries a whole setup. */
export function parseSimulatorQuery(params: URLSearchParams): SimulatorQuery {
  const d = discipline(params.get("d"));
  const role = params.get("r") as RoleId | null;
  const rotation = Number(params.get("s"));
  const setup = d === undefined || role === null || !Number.isInteger(rotation) ? null : sanitizeSetup({ discipline: d, net: params.get("n") === "m" ? "men" : params.get("n") === "w" ? "women" : null, role, rotation, serving: params.get("sv") === "1", bestOf: Number(params.get("b") ?? 1) });
  const view = VIEWS.find((candidate) => candidate === params.get("v"));
  const layout = LAYOUTS.find((candidate) => candidate === params.get("l"));
  const log = params.get("log");
  const commands = log === null || log === "" ? [] : log.split("~").map((code) => CHOICES_CODEC.decode(code)).filter((command): command is RallyChoices => command !== null);
  return { setup, ...(view === undefined ? {} : { view }), ...(layout === undefined ? {} : { layout }), commands };
}

function subscribe(listener: () => void): () => void {
  window.addEventListener("hashchange", listener);
  return () => window.removeEventListener("hashchange", listener);
}

const hash = (): string => window.location.hash;

/** 🪝️ The current address: its route and query, and the functions that move it. A replace keeps the history short while state changes. */
export function useAddress(): { readonly route: Route; readonly params: URLSearchParams; readonly hash: string; readonly navigate: (hash: string, replace?: boolean) => void } {
  const current = useSyncExternalStore(subscribe, hash, () => "");
  const navigate = useCallback((next: string, replace = false): void => {
    if (next === window.location.hash) return;
    if (!replace) return void (window.location.hash = next);
    window.history.replaceState(window.history.state, "", next);
    window.dispatchEvent(new HashChangeEvent("hashchange"));
  }, []);
  return { ...parseAddress(current), hash: current, navigate };
}
