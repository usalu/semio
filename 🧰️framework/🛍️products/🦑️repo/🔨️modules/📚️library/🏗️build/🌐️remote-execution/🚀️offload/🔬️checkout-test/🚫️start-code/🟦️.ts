import list from "./🔣️.json" with {type:"json"};

/** 🚫️ The paths of a changeset that belong to the code a worker's copy must never bring itself: what starts a job, builds its copy or publishes tools. The imports of the files under `walked` are watched, because in a copy they hold a lock or run before one. The worker's own folders are listed without their imports: there the installed worker's text decides, not the copy's.
 * @see ./🧬️schema/🔣️.json */
export function checkoutTestStartCodeV1(paths:readonly string[]):readonly string[]{
 return paths.filter(path=>list.folders.some(folder=>path.startsWith(folder))&&!path.split("/").some(segment=>list.excluded.includes(segment)));
}

/** 🗣️ The one line a changeset of start code is kept on this machine with. */
export const checkoutTestStartCodeTextV1=(paths:readonly string[]):string=>(["en","de"] as const).map(language=>list.text[language].replace("{path}",paths[0]!.split("/").slice(-3).join("/"))).join(" / ");
