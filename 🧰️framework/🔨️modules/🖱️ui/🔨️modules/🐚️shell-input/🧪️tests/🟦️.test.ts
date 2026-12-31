import {expect,test} from "vitest";
import {activeShellRoot,registerShellActivityRoot,shellInputLayersV1,shellInputRootV1,shellOwnsInputV1,subscribeShellActivityV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("shell layers stay with the innermost input owner",()=>{
 const left=document.createElement("section"),nested=document.createElement("section"),right=document.createElement("section"),outside=document.createElement("div");
 const targets={left,nested,right,outside,page:document.body};document.body.append(left,right,outside);left.append(nested);
 for(const [name,root] of Object.entries({left,nested,right,outside})){const layer=document.createElement("div");layer.dataset.layer=name;root.append(layer);}
 let changes=0;const unsubscribe=subscribeShellActivityV1(()=>changes++),releases=[left,nested,right].map(registerShellActivityRoot);
 try{
  expect(activeShellRoot()).toBe(left);
  for(const row of fixture.cases){const target=targets[row.target as keyof typeof targets];expect(shellInputLayersV1(target,"[data-layer]").map(el=>el.dataset.layer),row.target).toEqual(row.layers);}
  expect(shellOwnsInputV1(left,nested)).toBe(false);expect(shellOwnsInputV1(nested,nested)).toBe(true);expect(shellInputRootV1(outside)).toBeNull();
  right.dispatchEvent(new Event("pointerdown",{bubbles:true}));expect(activeShellRoot()).toBe(right);expect(shellOwnsInputV1(right,document.body)).toBe(true);expect(shellOwnsInputV1(left,document.body)).toBe(false);expect(changes).toBeGreaterThan(0);
 }finally{releases.forEach(release=>release());unsubscribe();left.remove();right.remove();outside.remove();}
 expect(activeShellRoot()).toBeNull();
});

test("duplicate registrations retain ownership until the last release",()=>{
 const root=document.createElement("div");document.body.append(root);const first=registerShellActivityRoot(root),second=registerShellActivityRoot(root);
 try{first();first();expect(activeShellRoot()).toBe(root);second();expect(activeShellRoot()).toBeNull();}finally{first();second();root.remove();}
});

test("retiring an active nested shell returns page shortcuts to its mounted parent", () => {
 const roots = { other: document.createElement("section"), parent: document.createElement("section"), child: document.createElement("section") };
 document.body.append(roots.other, roots.parent); roots.parent.append(roots.child);
 const releases = fixture.retirement.registered.map(name => registerShellActivityRoot(roots[name as keyof typeof roots]));
 try {
  roots.child.dispatchEvent(new Event("pointerdown", { bubbles: true }));
  expect(activeShellRoot()).toBe(roots[fixture.retirement.active as keyof typeof roots]);
  roots.child.remove(); releases[2]!();
  expect(activeShellRoot()).toBe(roots[fixture.retirement.after as keyof typeof roots]);
  expect(shellOwnsInputV1(roots.parent, document.body)).toBe(true);
  expect(shellOwnsInputV1(roots.other, document.body)).toBe(false);
  const received: string[] = [];
  const handle = (event: KeyboardEvent) => { for (const name of ["other", "parent"] as const) if (shellOwnsInputV1(roots[name], event.target)) received.push(name); };
  document.addEventListener("keydown", handle);
  try { document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true })); } finally { document.removeEventListener("keydown", handle); }
  expect(received).toEqual([fixture.retirement.after]);
 } finally { releases.forEach(release => release()); roots.other.remove(); roots.parent.remove(); }
});

test("keeps activity and floating layers in the owning document", () => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  const page = frame.contentDocument!;
  const roots = { main: document.createElement("section"), one: page.createElement("section"), two: page.createElement("section") };
  document.body.append(roots.main);
  page.body.append(roots.one, roots.two);
  const releases = Object.entries(roots).map(([id, root]) => {
    root.id = id;
    root.innerHTML = "<button data-layer></button>";
    return registerShellActivityRoot(root);
  });
  try {
    for (const row of fixture.pages) {
      const root = roots[row.target as keyof typeof roots];
      root.firstChild!.dispatchEvent(new Event("pointerdown", { bubbles: true }));
      expect(shellInputRootV1(document)).toBe(roots.main);
      expect(shellInputRootV1(page)?.id).toBe(row.frame);
      expect(shellInputRootV1(page.defaultView)?.id).toBe(row.frame);
      expect(shellInputLayersV1(page.body, "[data-layer]").map(layer => layer.parentElement?.id)).toEqual([row.frame]);
      expect(shellOwnsInputV1(roots.main, page.body)).toBe(false);
      expect(shellOwnsInputV1(root, root.firstChild)).toBe(true);
    }
    releases[2]!();
    expect(shellInputRootV1(page)).toBe(roots.one);
  } finally {
    releases.forEach(release => release());
    frame.remove();
    roots.main.remove();
  }
});
