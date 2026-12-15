import adapter from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🚫️browser-externalized/🟦️.ts";
for (const id of ["reached", "clean"]) {
  const s = adapter.scenarios[id]!;
  console.log(id, "subject", JSON.stringify(await s.subject!({} as never)));
  console.log(id, "oracle", JSON.stringify(await s.oracle!({} as never)));
}
