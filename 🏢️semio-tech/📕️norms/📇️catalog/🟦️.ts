import publication from "./🔣️.json" with { type: "json" };
import { parseCatalogPublicationV1 } from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts";

/** 📣️ The Norms-owned catalog source scope, independent of Play's full publication. */
export function normsCatalogPublicationV1() { return parseCatalogPublicationV1(publication); }

/** 🔏️ Requires the retained source to declare the same Norms catalog authority as the runner. */
export function requireNormsCatalogDeclarationV1(value: unknown) {
  const held = parseCatalogPublicationV1(value);
  if (JSON.stringify(held) !== JSON.stringify(normsCatalogPublicationV1())) throw Error("The held source has a different Norms catalog declaration");
  return held;
}
