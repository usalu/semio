/** 🎭️ Stand-in for the editor in rehearsals: an editor surface, a dropped glTF listed as tree items and persistence in web storage. */
const locale = navigator.language.startsWith("de") ? "de" : "en";
document.documentElement.lang = locale;
const root = document.querySelector("#root");
root.innerHTML = `<div data-surface-role="editor"><canvas width="360" height="200" style="max-width:100%"></canvas></div><ul role="tree"></ul>`;
const render = () => {
  root.querySelector("ul").replaceChildren(...JSON.parse(localStorage.getItem("stand-in") ?? "[]").map(name => {
    const item = document.createElement("li");
    item.setAttribute("role", "treeitem");
    item.textContent = name;
    return item;
  }));
};
const keep = names => { localStorage.setItem("stand-in", JSON.stringify(names)); render(); };
document.addEventListener("dragover", event => event.preventDefault());
document.addEventListener("drop", async event => {
  event.preventDefault();
  keep(JSON.parse(await event.dataTransfer.files[0].text()).nodes.map(node => node.name));
});
render();
