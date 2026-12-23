/** 🧪️ The repository's React renderer Vitest config narrowed to the one suite named by `SEMIO_ONE_SUITE`, so a suite no runner includes can still be run. */
import base from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";

export default { ...base, test: { ...base.test, include: [`../../../../../../../../../../${process.env.SEMIO_ONE_SUITE}`], includeSource: [] } };
