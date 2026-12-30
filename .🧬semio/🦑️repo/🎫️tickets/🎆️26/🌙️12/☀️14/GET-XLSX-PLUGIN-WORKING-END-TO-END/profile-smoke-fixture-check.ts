/** 📚 Writes the two profile fixtures for independent OPC inspection. */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { profileFixture } from "./profile-smoke-fixture.ts";
const out = join(import.meta.dir, "🗑️generated", "profile-smoke-journey"); mkdirSync(out, {recursive: true});
writeFileSync(join(out, "strict-input.xlsx"), profileFixture(true));
writeFileSync(join(out, "transitional-input.xlsx"), profileFixture(false));
