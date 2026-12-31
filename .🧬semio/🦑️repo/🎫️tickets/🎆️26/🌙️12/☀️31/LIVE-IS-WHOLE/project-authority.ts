/** 🧭️ Prints the mutation authority projection of the taxonomy below a given root, made by the generator's own function; writes nothing. Usage: bun project-authority.ts <root with 📋️project.json and the taxonomy> */
import { mutationAuthorityProjection } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts";
process.stdout.write(mutationAuthorityProjection(process.argv[2]!));
