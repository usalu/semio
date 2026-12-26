import { bootGisDevelopment } from "./🧩️boot.ts";

const mounted = await bootGisDevelopment([]);
if (import.meta.hot) import.meta.hot.dispose(() => mounted.dispose());
