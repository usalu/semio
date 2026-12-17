import { installHeldDrawInventory } from "./draw-held-inventory";

await installHeldDrawInventory(process.env.DRAW_BROWSER_HELD_ROOT ?? "");
