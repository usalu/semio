import { expect, test } from "bun:test";
import { formsNativeCommands } from "./forms-native.ts";
import rows from "./forms-native-targets.json";

test("the release native gate covers the library workspace and both explicit Forms integration owners", () => {
  const commands = formsNativeCommands("capture.json");
  expect(commands).toHaveLength(rows.length);
  for (const [index, row] of rows.entries()) {
    const actual = commands[index]!;
    expect(actual.slice(0, 3)).toEqual(["--store=shared", "--configuration=prototype", "--parallelism=1"]);
    expect(actual.slice(actual.indexOf("--") + 1, -row.arguments.length)).toEqual(["test", "--locked", "--manifest-path", row.manifest]);
    expect(actual.slice(-row.arguments.length)).toEqual(row.arguments);
    expect(actual.includes("--capture=capture.json")).toBe(row.capture);
  }
});
