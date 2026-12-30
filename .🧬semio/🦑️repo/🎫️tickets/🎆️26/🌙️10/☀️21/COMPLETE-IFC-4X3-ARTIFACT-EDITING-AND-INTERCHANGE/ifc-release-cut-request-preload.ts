import { plugin } from "bun";
import { readFile } from "node:fs/promises";
const ifc = JSON.parse(await readFile(new URL("./ifc-release-cut-request.schema.json", import.meta.url), "utf8"));
plugin({ name:"ifc-release-cut-request-overlay", setup(build) {
  build.onLoad({filter:/🌱️birth\/🧬️schema\/🔣️\.json$/}, async args => {
    const schema = JSON.parse(await readFile(args.path,"utf8"));
    if (!schema.$defs?.PlaygroundRequest) return { contents: `export default ${JSON.stringify(schema)};`, loader:"js" };
    const request = schema.$defs.PlaygroundRequest;
    request.allOf = [{ if: ifc, then: {}, else: { allOf: request.allOf } }];
    return { contents: `export default ${JSON.stringify(schema)};`, loader:"js" };
  });
} });
