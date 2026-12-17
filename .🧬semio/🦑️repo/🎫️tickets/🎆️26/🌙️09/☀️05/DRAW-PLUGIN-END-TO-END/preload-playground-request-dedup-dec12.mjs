import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const source = resolve(process.env.DRAW_PLAYGROUND_REQUEST_SOURCE);
const original = "662372b84eb36cfd72d0a20b7510010306a76ea3a3101c394d44cb554b889d48";
assert.equal(createHash("sha256").update(readFileSync(source)).digest("hex"), original);
const contents = readFileSync(new URL("./🗑️generated/playground-request-dedup.ts", import.meta.url), "utf8");
Bun.plugin({
    name: "Guarded playground parser",
    setup(builder) {
        builder.onLoad({ filter: /📨️playground-request\/🟦️\.ts$/u }, ({ path }) => {
            assert.equal(resolve(path), source);
            return { contents, loader: "ts" };
        });
    },
});
