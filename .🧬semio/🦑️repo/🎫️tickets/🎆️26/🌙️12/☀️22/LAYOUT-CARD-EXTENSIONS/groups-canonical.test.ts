/** 🧺️ Runs the Layout canonical schema and mutation suite under `repo test-file`. */
import { expect, test } from "bun:test";
import { runLayoutCanonicalTests } from '../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪪️native-json/🧪️tests/run.ts';
test("layout canonical suite", () => { expect(runLayoutCanonicalTests(process.cwd()).semantic.variants).toBeGreaterThan(60); }, 280_000);
