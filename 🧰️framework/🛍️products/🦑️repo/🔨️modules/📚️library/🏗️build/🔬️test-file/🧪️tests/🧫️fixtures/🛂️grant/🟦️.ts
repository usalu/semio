import * as bun from "bun:test";

bun.test("the local child inherits the environment of its capacity grant", () => {
  bun.expect(process.env.SEMIO_TEST_FILE_GRANT).toBe("held");
});
