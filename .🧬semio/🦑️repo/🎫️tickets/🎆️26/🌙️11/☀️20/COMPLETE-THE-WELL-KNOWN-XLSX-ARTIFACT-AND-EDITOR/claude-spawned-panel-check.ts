import {spawnedGuestBodyKeyOfV1, spawnedPanelBodyKeyV1, treeWindowViewFieldsOfProgramV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
const ids = ["stdio-office-3", "stdio-office-4"], row = "a␟b";
const resolver = spawnedGuestBodyKeyOfV1([{id: "main", bodyKey: "main-body"}], ["framework.history"]);
const mk = (bodyKey: string) => ({treeWindows: [{bodyKey, nodeKey: row, open: true, offset: 0, rows: 2}]});
console.log(JSON.stringify(treeWindowViewFieldsOfProgramV1(mk(spawnedPanelBodyKeyV1("stdio-office-3", "framework.history")), "stdio-office-3", ids, resolver)));
console.log(JSON.stringify(treeWindowViewFieldsOfProgramV1(mk(spawnedPanelBodyKeyV1("stdio-office-3", "framework.history")), "stdio-office-4", ids, resolver)));
console.log(JSON.stringify(treeWindowViewFieldsOfProgramV1(mk("framework.history"), "stdio-office-3", ids, resolver)));
