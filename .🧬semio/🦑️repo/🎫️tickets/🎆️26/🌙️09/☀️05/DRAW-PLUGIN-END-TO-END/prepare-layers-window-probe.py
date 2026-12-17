from pathlib import Path
import sys
ticket = Path(sys.argv[1])
probe = ticket / "probe-repeat-svg-import.ts"
wrapper = ticket / "run-fresh-draw-browser.ts"
before = probe.read_text()
wrapper_before = wrapper.read_text()
anchor = '        ["mixed-first", [192]],'
assert before.count(anchor) == 1
modified = before.replace(anchor, anchor + '\n        ["mixed-window", [768]],')
anchor = '                const failure = treeFailure ?? runtimeFault;\n'
assert modified.count(anchor) == 1
modified = modified.replace(anchor, '''                let windowFailure: string | null = null;
                if (!treeFailure && scenario === "mixed-window") {
                    const window = page.locator('[data-tree-window-key="svg"]').first();
                    const row = (index: number) => window.locator('[role="treeitem"][aria-level="2"][aria-posinset="' + index + '"][aria-setsize="' + count + '"]');
                    try {
                        await row(1).waitFor({state:"visible",timeout:10000});
                        const scroll = (edge: "first" | "last") => window.evaluate((element, edge) => {
                            for (let parent = element.parentElement; parent; parent = parent.parentElement) {
                                if (parent.scrollHeight - parent.clientHeight < 2) continue;
                                if (!/^(auto|scroll|overlay)$/u.test(getComputedStyle(parent).overflowY)) continue;
                                parent.scrollTop = edge === "first" ? 0 : parent.scrollHeight;
                                return parent.scrollTop;
                            }
                            throw Error("Layers tree has no scrollable viewport");
                        }, edge);
                        assert(await scroll("last") > 0);
                        await row(count).waitFor({state:"visible",timeout:15000});
                        assert(await window.locator('[role="treeitem"]').count() < count);
                        assert.equal(await scroll("first"),0);
                        await row(1).waitFor({state:"visible",timeout:15000});
                    } catch (error) {
                        windowFailure = String(error);
                    }
                }
                const failure = treeFailure ?? windowFailure ?? runtimeFault;
''')
anchor = 'failure,treeFailure,runtimeFault,logs:'
assert modified.count(anchor) == 1
modified = modified.replace(anchor,'failure,treeFailure,windowFailure,runtimeFault,logs:')
assert wrapper_before.count('mixed-(first|repeat|attached|attached-export|attached-reload)') == 1
wrapper_next = wrapper_before.replace('mixed-(first|repeat|attached|attached-export|attached-reload)','mixed-(first|repeat|window|attached|attached-export|attached-reload)')
assert probe.read_text() == before and wrapper.read_text() == wrapper_before
probe.write_text(modified)
wrapper.write_text(wrapper_next)
